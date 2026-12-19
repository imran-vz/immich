import assert from 'node:assert/strict';
import { test } from 'node:test';
import { areasOf, findEquivalent, needsPort } from './commits.mjs';
import { diffContract, diffSchema, operationsUsedBy } from './contract.mjs';

const kinds = (before, after) => diffSchema(before, after).map(({ kind, name }) => `${kind}:${name}`);

const spec = (schemas, paths) => ({ paths, components: { schemas } });

const operation = (operationId, { request, response } = {}) => ({
  operationId,
  ...(request && { requestBody: { content: { 'application/json': { schema: { $ref: `#/components/schemas/${request}` } } } } }),
  responses: response
    ? { 200: { content: { 'application/json': { schema: { $ref: `#/components/schemas/${response}` } } } } }
    : { 204: {} },
});

test('treats OpenAPI 3.0 and 3.1 nullable spellings as equal', () => {
  assert.deepEqual(
    kinds(
      { properties: { a: { type: 'string', nullable: true }, b: { allOf: [{ $ref: '#/x/B' }], nullable: true } } },
      { properties: { a: { type: ['string', 'null'] }, b: { anyOf: [{ $ref: '#/x/B' }, { type: 'null' }] } } },
    ),
    [],
  );
});

test('classifies field changes', () => {
  assert.deepEqual(
    kinds(
      {
        required: ['gone', 'kept'],
        properties: { gone: {}, kept: { type: 'string' }, nulls: { type: 'string' }, rules: { type: 'string', pattern: 'a' } },
      },
      {
        required: ['fresh', 'kept'],
        properties: {
          kept: { type: 'number' },
          nulls: { type: ['string', 'null'] },
          rules: { type: 'string', pattern: 'b' },
          fresh: {},
        },
      },
    ),
    [
      'field-type-changed:kept',
      'field-can-now-be-null:nulls',
      'field-rules-changed:rules',
      'required-field-added:fresh',
      'field-removed:gone',
    ],
  );
});

test('a property named like an ignored key is still compared', () => {
  assert.deepEqual(kinds({ properties: { title: { type: 'string' } } }, { properties: { title: { type: 'number' } } }), [
    'field-type-changed:title',
  ]);
});

test('flags missing, moved and nested changes', () => {
  const before = spec(
    { Outer: { properties: { inner: { $ref: '#/components/schemas/Inner' } } }, Inner: { properties: {} }, Kind: { enum: ['A'] } },
    { '/outer': { get: operation('getOuter', { response: 'Outer' }), put: operation('update', { request: 'Kind' }) } },
  );
  const after = spec(
    {
      Outer: { properties: { inner: { $ref: '#/components/schemas/Inner' } } },
      Inner: { required: ['x'], properties: { x: { type: 'string' } } },
      Kind: { enum: ['A', 'B'] },
    },
    {
      '/outer': { get: operation('getOuter', { response: 'Outer' }), patch: operation('update', { request: 'Kind' }) },
      '/fresh': { get: operation('getFresh') },
    },
  );
  const { added, changed } = diffContract(before, after);
  assert.deepEqual(
    added.map(({ id }) => id),
    ['getFresh'],
  );
  assert.deepEqual(
    changed.map(({ id, details }) => [id, details.map(({ side, schema, kind, risk }) => [side, schema, kind, risk])]),
    [
      ['getOuter', [['response', 'Inner', 'required-field-added', true]]],
      [
        'update',
        [
          ['request', 'address', 'moved', true],
          ['request', 'Kind', 'value-added', true],
        ],
      ],
    ],
  );
});

test('an identical contract has no differences', () => {
  const same = spec({ A: { properties: {} } }, { '/a': { get: operation('getA', { response: 'A' }) } });
  const { added, removed, changed } = diffContract(same, structuredClone(same));
  assert.deepEqual([added, removed, changed], [[], [], []]);
});

test('finds operations by client call and by address', () => {
  const paths = {
    '/albums': { get: operation('getAllAlbums') },
    '/assets/{id}/thumbnail': { get: operation('viewAsset') },
    '/sync/stream': { post: operation('getSyncStream') },
    '/trash': { get: operation('getTrash') },
  };
  const source = `
    final albums = await api.getAllAlbumsWithHttpInfo(shared: true);
    "$endpoint/assets/$id/thumbnail?size=preview"
    final endpoint = "\${_api.apiClient.basePath}/sync/stream";
  `;
  assert.deepEqual([...operationsUsedBy(spec({}, paths), source)].sort(), ['getAllAlbums', 'getSyncStream', 'viewAsset']);
});

test('decides which commits need a port', () => {
  const needed = (...files) => needsPort(areasOf(files));
  assert.equal(needed('server/src/services/library.service.ts'), true);
  assert.equal(needed('server/src/schema/migrations/1-Add.ts'), true);
  assert.equal(needed('machine-learning/immich_ml/main.py'), true);
  assert.equal(needed('server/Dockerfile'), true);
  assert.equal(needed('server/src/services/library.service.spec.ts', 'server/test/fixtures/a.ts'), false);
  assert.equal(needed('web/src/lib/a.ts', 'i18n/en.json', 'docs/docs/a.md', 'pnpm-lock.yaml'), false);
});

test('matches backports to their original commit', () => {
  const commit = (sha, subject, body = '', patchId = sha) => ({ sha, subject, body, patchId });
  const original = commit('aaaaaaaaaa', 'fix(server): thing (#100)');
  assert.equal(findEquivalent(commit('b', 'other words', '(cherry picked from commit aaaaaaaaaa)'), [original]), original);
  assert.equal(findEquivalent(commit('c', 'fix(server): thing (#101)'), [original]), original);
  assert.equal(findEquivalent(commit('d', 'renamed', '', 'aaaaaaaaaa'), [original]), original);
  assert.equal(findEquivalent(commit('e', 'fix(server): another thing (#102)'), [original]), undefined);
});
