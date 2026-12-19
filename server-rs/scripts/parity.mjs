#!/usr/bin/env node
import { readFileSync, writeFileSync } from 'node:fs';
import { relative, resolve } from 'node:path';

const e2eDir = resolve(import.meta.dirname, '../../e2e');

const usage = `usage: parity.mjs <command> ...
  normalize <vitest|playwright> <report.json> <out.json>   reporter JSON -> {file: {test: status}}
  merge-rerun <first.json> <rerun.json> <out.json>          failed then passed on rerun -> "flaky"
  failed-files <normalized.json>                            print files with failed tests, one per line
  combine <out.json> <suite>=<normalized.json>...           -> {suite: {file: {test: status}}}
  diff <baseline.json> <latest.json>                        print newly failing / newly passing / still failing
  summary <combined.json>                                   print per-suite counts`;

const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));
const writeJson = (path, value) => writeFileSync(path, JSON.stringify(sortDeep(value), null, 2) + '\n');

const sortDeep = (value) => {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    return value;
  }
  return Object.fromEntries(
    Object.keys(value)
      .sort()
      .map((key) => [key, sortDeep(value[key])]),
  );
};

const toRelative = (file) => relative(e2eDir, resolve(e2eDir, file));

const addUnique = (target, name, status) => {
  let key = name;
  for (let index = 2; key in target; index++) {
    key = `${name} (${index})`;
  }
  target[key] = status;
};

const vitestStatus = (status) => {
  if (status === 'passed' || status === 'failed') {
    return status;
  }
  return 'skipped';
};

const normalizeVitest = (report) => {
  const files = {};
  for (const result of report.testResults ?? []) {
    const file = toRelative(result.name);
    const tests = (files[file] ??= {});
    for (const assertion of result.assertionResults ?? []) {
      addUnique(tests, [...assertion.ancestorTitles, assertion.title].join(' > '), vitestStatus(assertion.status));
    }
    if (result.status === 'failed' && (result.assertionResults ?? []).every((a) => a.status !== 'failed')) {
      tests['<file>'] = 'failed';
    }
  }
  return files;
};

const playwrightStatus = (status) =>
  ({ expected: 'passed', unexpected: 'failed', flaky: 'flaky', skipped: 'skipped' })[status] ?? 'failed';

const normalizePlaywright = (report) => {
  const files = {};
  const rootDir = report.config?.rootDir ?? e2eDir;
  const visit = (suite, titles) => {
    for (const spec of suite.specs ?? []) {
      const file = toRelative(resolve(rootDir, spec.file ?? suite.file));
      const tests = (files[file] ??= {});
      for (const test of spec.tests ?? []) {
        addUnique(tests, [...titles, spec.title].join(' > '), playwrightStatus(test.status));
      }
    }
    for (const child of suite.suites ?? []) {
      visit(child, [...titles, child.title]);
    }
  };
  for (const suite of report.suites ?? []) {
    visit(suite, []);
  }
  for (const error of report.errors ?? []) {
    const file = error.location?.file ? toRelative(error.location.file) : '<global>';
    (files[file] ??= {})['<file>'] = 'failed';
  }
  return files;
};

const mergeRerun = (first, rerun) => {
  const merged = structuredClone(first);
  for (const [file, tests] of Object.entries(merged)) {
    for (const [name, status] of Object.entries(tests)) {
      if (status === 'failed' && rerun[file]?.[name] === 'passed') {
        tests[name] = 'flaky';
      }
    }
  }
  return merged;
};

const failedFiles = (normalized) =>
  Object.entries(normalized)
    .filter(([, tests]) => Object.values(tests).includes('failed'))
    .map(([file]) => file);

const isPassing = (status) => status === 'passed' || status === 'flaky';

const flatten = (combined) => {
  const flat = new Map();
  for (const [suite, files] of Object.entries(combined)) {
    for (const [file, tests] of Object.entries(files)) {
      for (const [name, status] of Object.entries(tests)) {
        flat.set(`${suite} | ${file} | ${name}`, status);
      }
    }
  }
  return flat;
};

const countBy = (files) => {
  const counts = { passed: 0, failed: 0, skipped: 0, flaky: 0 };
  for (const tests of Object.values(files)) {
    for (const status of Object.values(tests)) {
      counts[status] = (counts[status] ?? 0) + 1;
    }
  }
  return counts;
};

const summary = (combined) => {
  for (const [suite, files] of Object.entries(combined)) {
    const counts = countBy(files);
    const parts = Object.entries(counts).map(([status, count]) => `${status}=${count}`);
    console.log(`${suite}: files=${Object.keys(files).length} ${parts.join(' ')}`);
  }
};

const diff = (baseline, latest) => {
  const before = flatten(baseline);
  const after = flatten(latest);
  const newlyFailing = [];
  const newlyPassing = [];
  const stillFailing = [];
  const missing = [];
  for (const [key, status] of before) {
    const now = after.get(key);
    if (now === undefined) {
      if (isPassing(status)) {
        missing.push(key);
      }
      continue;
    }
    if (isPassing(status) && !isPassing(now)) {
      newlyFailing.push(`${key} [${now}]`);
    } else if (!isPassing(status) && isPassing(now)) {
      newlyPassing.push(`${key} [${status} -> ${now}]`);
    } else if (status === 'failed' && now === 'failed') {
      stillFailing.push(key);
    }
  }
  const added = [...after.keys()].filter((key) => !before.has(key));
  const section = (title, items) => {
    console.log(`\n== ${title} (${items.length})`);
    for (const item of items) {
      console.log(`  ${item}`);
    }
  };
  section('newly failing (passed on Node, not passing on Rust)', newlyFailing);
  section('missing (passed on Node, not reported on Rust)', missing);
  section('newly passing (not passing on Node, passing on Rust)', newlyPassing);
  section('still failing (failed on both)', stillFailing);
  section('not in baseline', added);
  console.log('\n== summary');
  console.log('baseline:');
  summary(baseline);
  console.log('latest:');
  summary(latest);
  const parityTotal = [...before.values()].filter(isPassing).length;
  const parityPassing = [...before].filter(([key, status]) => isPassing(status) && isPassing(after.get(key))).length;
  console.log(`parity: ${parityPassing}/${parityTotal} baseline-passing tests pass on Rust`);
};

const [command, ...args] = process.argv.slice(2);

switch (command) {
  case 'normalize': {
    const [kind, input, output] = args;
    const report = readJson(input);
    writeJson(output, kind === 'playwright' ? normalizePlaywright(report) : normalizeVitest(report));
    break;
  }
  case 'merge-rerun': {
    const [first, rerun, output] = args;
    writeJson(output, mergeRerun(readJson(first), readJson(rerun)));
    break;
  }
  case 'failed-files': {
    for (const file of failedFiles(readJson(args[0]))) {
      console.log(file);
    }
    break;
  }
  case 'combine': {
    const [output, ...pairs] = args;
    const combined = {};
    for (const pair of pairs) {
      const [suite, path] = pair.split('=');
      combined[suite] = readJson(path);
    }
    writeJson(output, combined);
    break;
  }
  case 'diff': {
    diff(readJson(args[0]), readJson(args[1]));
    break;
  }
  case 'summary': {
    summary(readJson(args[0]));
    break;
  }
  default: {
    console.log(usage);
    process.exit(command === '--help' || command === '-h' ? 0 : 1);
  }
}
