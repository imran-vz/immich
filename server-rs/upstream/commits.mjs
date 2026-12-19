const RULES = [
  ['tests', /\.(spec|test|e2e-spec)\.ts$|^server\/test\/|^e2e\/|^web\/test\/|^machine-learning\/test_|\/__fixtures__\//],
  ['API contract', /^open-api\/immich-openapi-specs\.json$/],
  ['database', /^server\/src\/schema\//],
  ['machine learning', /^machine-learning\/(immich_ml|.*\.toml$)/],
  ['image library', /^native\/crates\//],
  ['plugins', /^packages\/plugin-(core|sdk)\/.*(?<!CHANGELOG\.md)$/],
  ['image build', /^server\/(Dockerfile|bin\/)|^machine-learning\/Dockerfile$/],
  ['server', /^server\/(src\/|helmet\.json|resources\/)/],
  ['web', /^(web|i18n|packages\/(sdk|ui))\//],
  ['mobile app', /^mobile\//],
];

export const PORT_AREAS = new Set([
  'API contract',
  'database',
  'machine learning',
  'image library',
  'plugins',
  'image build',
  'server',
]);

export const areaOf = (file) => RULES.find(([, pattern]) => pattern.test(file))?.[0] ?? 'other';

export const areasOf = (files) => [...new Set(files.map(areaOf))];

export const needsPort = (areas) => areas.some((area) => PORT_AREAS.has(area));

export const normalizeSubject = (subject) =>
  subject
    .replaceAll(/\s*\(#\d+\)/g, '')
    .trim()
    .toLowerCase();

export const cherryPickSources = (body) =>
  [...body.matchAll(/cherry picked from commit ([\da-f]{7,40})/g)].map((match) => match[1]);

export const findEquivalent = (commit, candidates) => {
  const sources = cherryPickSources(commit.body);
  return candidates.find(
    (candidate) =>
      candidate.sha === commit.sha ||
      sources.some((source) => candidate.sha.startsWith(source)) ||
      cherryPickSources(candidate.body).some((source) => commit.sha.startsWith(source)) ||
      (candidate.patchId !== undefined && candidate.patchId === commit.patchId) ||
      normalizeSubject(candidate.subject) === normalizeSubject(commit.subject),
  );
};
