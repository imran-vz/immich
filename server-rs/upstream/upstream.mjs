#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { areasOf, findEquivalent, needsPort } from './commits.mjs';
import { diffContract, operationsUsedBy } from './contract.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, '..', '..');
const LEDGER = join(HERE, 'ledger.json');
const SPEC = 'open-api/immich-openapi-specs.json';
const VERSION_GATES = [
  'mobile/lib/domain/models/server_capability.model.dart',
  'mobile/lib/models/server_info/server_version.model.dart',
  'mobile/lib/utils/version_compatibility.dart',
];
const VERSION_BUMP = /^chore: version v/;
const MAIN = 'refs/upstream/main';
const STATUSES = ['ported', 'not-needed'];
const USAGE = `usage:
  upstream.mjs check [app version, default: newest stable release] [--from <ref>] [--json]
  upstream.mjs resolve <commit> <${STATUSES.join('|')}> <note>
  upstream.mjs advance <upstream main commit>`;

const git = (args, options = {}) =>
  execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['pipe', 'pipe', 'pipe'], ...options });

const succeeds = (args) => {
  try {
    git(args);
    return true;
  } catch {
    return false;
  }
};

const readLedger = () => JSON.parse(readFileSync(LEDGER, 'utf8'));
const writeLedger = (ledger) => writeFileSync(LEDGER, `${JSON.stringify(ledger, null, 2)}\n`);
const short = (sha) => sha.slice(0, 9);
const tagRef = (version) => `refs/upstream/tags/${version}`;

const compareVersions = (left, right) => {
  const parse = (version) => version.replace(/^v/, '').split('.').map(Number);
  const [a, b] = [parse(left), parse(right)];
  return a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
};

const stableVersions = (repository) =>
  git(['ls-remote', '--tags', '--refs', repository, 'v*'])
    .split('\n')
    .map((line) => line.split('refs/tags/')[1])
    .filter((tag) => /^v\d+\.\d+\.\d+$/.test(tag ?? ''))
    .sort(compareVersions);

const patchIds = (range) => {
  const patches = git(['log', '-p', '--no-merges', ...range]);
  const lines = git(['patch-id', '--stable'], { input: patches }).trim().split('\n').filter(Boolean);
  return new Map(lines.map((line) => line.split(' ').reverse()));
};

const readCommits = (...range) => {
  const ids = patchIds(range);
  return git(['log', '--no-merges', '--name-only', '--date=short', '--format=%x1e%H%x1f%cd%x1f%s%x1f%b%x1f', ...range])
    .split('\u001E')
    .slice(1)
    .map((record) => {
      const [sha, date, subject, body, files] = record.split('\u001F');
      const areas = areasOf(files.trim().split('\n').filter(Boolean));
      return { sha, date, subject, body, areas, patchId: ids.get(sha) };
    });
};

const readSpec = (ref) => JSON.parse(git(['show', `${ref}:${SPEC}`]));

const readAppSource = (ref) =>
  git(['grep', '-hIE', '.', ref, '--', 'mobile/lib/*.dart', 'mobile/ios/*.swift', 'mobile/android/*.kt', ':!*.g.dart', ':!mobile/lib/generated']);

const versionGateDiff = (from, to) => {
  const present = VERSION_GATES.filter((file) => succeeds(['cat-file', '-e', `${to}:${file}`]));
  const missing = VERSION_GATES.filter((file) => !present.includes(file));
  const lines = git(['diff', '-U0', from, to, '--', ...VERSION_GATES])
    .split('\n')
    .filter((line) => /^[+-](?![+-])/.test(line) && line.slice(1).trim() !== '');
  return { lines, missing };
};

const inspect = ({ version, from }) => {
  const ledger = readLedger();
  const base = git(['rev-parse', '--verify', `${from ?? ledger.portedThrough}^{commit}`]).trim();
  const versions = stableVersions(ledger.repository);
  const latest = versions.at(-1);
  const target = version ? `v${version.replace(/^v/, '')}` : latest;
  if (!versions.includes(target)) {
    throw new Error(`${target} is not a stable Immich release; the newest is ${latest}`);
  }
  git(['fetch', '--quiet', '--no-tags', ledger.repository, `+refs/heads/main:${MAIN}`, `+refs/tags/${target}:${tagRef(target)}`]);

  const release = tagRef(target);
  const contract = diffContract(readSpec(base), readSpec(release));
  const used = operationsUsedBy(readSpec(release), readAppSource(release));

  const onMain = readCommits(`${base}..${MAIN}`);
  const onRelease = readCommits(release, `^${base}`);
  const knownInBase = readCommits(base, `^${git(['merge-base', base, release]).trim()}`);
  const mergedAlready = new Set(
    onMain.filter(({ sha }) => succeeds(['merge-base', '--is-ancestor', sha, 'HEAD'])).map(({ sha }) => sha),
  );
  const main = new Set(onMain.map(({ sha }) => sha));
  const isResolved = ({ sha }) => sha in ledger.changes;
  const describe = (commit) => ({
    sha: commit.sha,
    date: commit.date,
    subject: commit.subject,
    areas: commit.areas,
    inRelease: main.has(commit.sha) && findEquivalent(commit, onRelease) !== undefined,
    merged: mergedAlready.has(commit.sha),
  });
  const releaseOnly = onRelease.filter(
    (commit) =>
      !VERSION_BUMP.test(commit.subject) && !findEquivalent(commit, onMain) && !findEquivalent(commit, knownInBase),
  );

  return {
    base,
    latest,
    target,
    main: git(['rev-parse', MAIN]).trim(),
    reports: readSpec('HEAD').info.version,
    usedCount: used.size,
    app: {
      missing: contract.added.filter(({ id }) => used.has(id)),
      changed: contract.changed.filter(({ id }) => used.has(id)),
      unusedAdded: contract.added.filter(({ id }) => !used.has(id)).length,
      unusedChanged: contract.changed.filter(({ id }) => !used.has(id)).length,
      gates: versionGateDiff(base, release),
    },
    toPort: onMain.filter((commit) => needsPort(commit.areas) && !isResolved(commit)).map(describe),
    releaseOnly: releaseOnly.filter((commit) => needsPort(commit.areas) && !isResolved(commit)).map(describe),
    resolved: onMain.filter((commit) => isResolved(commit)).length,
    comesWithMerge: onMain.filter(({ areas }) => !needsPort(areas) && areas.includes('web')).length,
    ignored: onMain.filter(({ areas }) => !needsPort(areas) && !areas.includes('web')).length,
  };
};

const listSome = (items, limit = 5) =>
  items.length > limit ? `${items.slice(0, limit).join(', ')} and ${items.length - limit} more` : items.join(', ');

const formatChanges = (operations) => {
  const groups = new Map();
  for (const { id, details } of operations) {
    for (const { side, schema, kind, name, risk } of details) {
      const key = schema === 'parameters' || schema === 'body' || schema === 'address' ? `${id} ${schema}` : schema;
      const group = groups.get(`${side} ${key}`) ?? { side, key, risk: false, users: new Set(), kinds: new Map() };
      group.users.add(id);
      group.risk ||= risk;
      const label = `${risk ? '!' : '-'} ${kind.replaceAll('-', ' ')}`;
      group.kinds.set(label, (group.kinds.get(label) ?? new Set()).add(name));
      groups.set(`${side} ${key}`, group);
    }
  }
  return [...groups.values()]
    .sort((left, right) => Number(right.risk) - Number(left.risk))
    .flatMap(({ side, key, users, kinds }) => [
      `    ${key} (${side} of ${listSome([...users], 4)})`,
      ...[...kinds].sort().map(([label, names]) => `      ${label}: ${listSome([...names].filter(Boolean), 12)}`.replace(/: $/, '')),
    ]);
};

const formatCommit = ({ sha, date, subject, areas, inRelease, merged }) =>
  `  ${short(sha)} ${date} [${areas.join(', ')}] ${subject}${inRelease ? ' {in release}' : ''}${merged ? ' {merged, not marked}' : ''}`;

const verdict = ({ missing, changed, gates }) => {
  if (missing.length > 0 || changed.some(({ details }) => details.some(({ risk }) => risk))) {
    return 'AT RISK: the app uses API that differs from what the Rust server implements';
  }
  if (changed.length > 0 || gates.lines.length > 0 || gates.missing.length > 0) {
    return 'PROBABLY FINE: only additive or version-check differences, read them below';
  }
  return 'COMPATIBLE: no API difference for anything the app uses';
};

const printReport = (report) => {
  const { app } = report;
  const lines = [
    `Ported through  ${short(report.base)}`,
    `App release     ${report.target}${report.target === report.latest ? ' (newest stable)' : ` (newest stable is ${report.latest})`}`,
    `Upstream main   ${short(report.main)}`,
    `Server version  ${report.reports} (what this branch tells the app)`,
    '',
    `APP ${report.target}: ${verdict(app)}`,
    `  ${report.usedCount} API operations found in the app; differences in API it does not use: ${app.unusedAdded} new, ${app.unusedChanged} changed`,
  ];
  if (app.missing.length > 0) {
    lines.push('  Missing from the Rust server:', ...app.missing.map(({ id, method, path }) => `    ${id} ${method} ${path}`));
  }
  if (app.changed.length > 0) {
    lines.push(`  Changed, ${app.changed.length} operations (! = could break the app):`, ...formatChanges(app.changed));
  }
  if (app.gates.lines.length > 0) {
    lines.push('  App version checks changed:', ...app.gates.lines.map((line) => `    ${line}`));
  }
  if (app.gates.missing.length > 0) {
    lines.push('  App version check files moved, update VERSION_GATES:', ...app.gates.missing.map((file) => `    ${file}`));
  }
  lines.push(
    '',
    `TO PORT: ${report.toPort.length} upstream changes (${report.resolved} already resolved)`,
    ...report.toPort.map(formatCommit),
  );
  if (report.releaseOnly.length > 0) {
    lines.push('', `ONLY IN ${report.target}, NOT ON MAIN: ${report.releaseOnly.length}`, ...report.releaseOnly.map(formatCommit));
  }
  lines.push('', `NO PORT NEEDED: ${report.comesWithMerge} web changes arrive with a merge, ${report.ignored} others`);
  console.log(lines.join('\n'));
};

const resolveChange = (revision, status, note) => {
  if (!revision || !STATUSES.includes(status) || !note) {
    throw new Error(USAGE);
  }
  const sha = git(['rev-parse', '--verify', `${revision}^{commit}`]).trim();
  const ledger = readLedger();
  ledger.changes[sha] = { status, subject: git(['log', '-1', '--format=%s', sha]).trim(), note };
  writeLedger(ledger);
  console.log(`${short(sha)} marked ${status}`);
};

const advance = (revision) => {
  if (!revision) {
    throw new Error(USAGE);
  }
  const ledger = readLedger();
  const sha = git(['rev-parse', '--verify', `${revision}^{commit}`]).trim();
  if (!succeeds(['merge-base', '--is-ancestor', ledger.portedThrough, sha]) || !succeeds(['merge-base', '--is-ancestor', sha, MAIN])) {
    throw new Error(`${short(sha)} is not on upstream main after ${short(ledger.portedThrough)}`);
  }
  if (!succeeds(['merge-base', '--is-ancestor', sha, 'HEAD'])) {
    throw new Error(`${short(sha)} is not merged into this branch yet`);
  }
  const open = readCommits(`${ledger.portedThrough}..${sha}`).filter(
    (commit) => needsPort(commit.areas) && !(commit.sha in ledger.changes),
  );
  if (open.length > 0) {
    throw new Error(`${open.length} changes are not resolved:\n${open.map(formatCommit).join('\n')}`);
  }
  ledger.portedThrough = sha;
  ledger.changes = Object.fromEntries(
    Object.entries(ledger.changes).filter(([change]) => !succeeds(['merge-base', '--is-ancestor', change, sha])),
  );
  writeLedger(ledger);
  console.log(`ported through ${short(sha)}`);
};

const takeOption = (args, name) => {
  const index = args.indexOf(name);
  return index === -1 ? undefined : args.splice(index, 2)[1];
};

const main = () => {
  const [command = 'check', ...args] = process.argv.slice(2);
  if (command === 'check') {
    const from = takeOption(args, '--from');
    const asJson = args.includes('--json');
    const report = inspect({ from, version: args.find((arg) => !arg.startsWith('--')) });
    return asJson ? console.log(JSON.stringify(report, null, 2)) : printReport(report);
  }
  if (command === 'resolve') {
    const [revision, status, ...note] = args;
    return resolveChange(revision, status, note.join(' '));
  }
  if (command === 'advance') {
    return advance(args[0]);
  }
  throw new Error(USAGE);
};

try {
  main();
} catch (error) {
  console.error(`error: ${error.stderr?.trim() || error.message}`);
  process.exitCode = 1;
}
