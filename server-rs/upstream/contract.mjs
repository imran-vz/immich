const METHODS = ['get', 'put', 'post', 'delete', 'patch', 'head', 'options'];
const CONSTRAINT_KEYS = new Set([
  'default',
  'format',
  'maximum',
  'maxItems',
  'maxLength',
  'minimum',
  'minItems',
  'minLength',
  'pattern',
]);
const IGNORED_KEYS = new Set(['description', 'summary', 'title', 'example', 'examples', 'deprecated', 'tags']);

const isObject = (value) => typeof value === 'object' && value !== null && !Array.isArray(value);

const normalize = (value) => {
  if (Array.isArray(value)) {
    return value.map(normalize);
  }
  if (!isObject(value)) {
    return value;
  }
  const { nullable, ...plain } = unwrap(value);
  const result = Object.fromEntries(
    Object.keys(plain)
      .filter((key) => !IGNORED_KEYS.has(key) && !key.startsWith('x-'))
      .sort()
      .map((key) => [key, key === 'properties' ? normalizeProperties(plain[key]) : normalize(plain[key])]),
  );
  return nullable ? withNull(result) : result;
};

const unwrap = ({ allOf, oneOf, ...rest }) => {
  if (oneOf) {
    return unwrap({ ...rest, allOf, anyOf: oneOf });
  }
  if (allOf?.length === 1) {
    return { ...rest, ...allOf[0] };
  }
  const union = rest.anyOf;
  if (union?.length === 2 && union.some(isNullType)) {
    const { anyOf: _anyOf, ...outer } = rest;
    return { ...outer, ...unwrap(union.find((item) => !isNullType(item))), nullable: true };
  }
  if (Array.isArray(rest.type) && rest.type.includes('null')) {
    const types = rest.type.filter((type) => type !== 'null');
    return { ...rest, type: types.length === 1 ? types[0] : types, nullable: true };
  }
  return allOf ? { ...rest, allOf } : rest;
};

const isNullType = (schema) => schema.type === 'null';

const withNull = (schema) => ({ ...schema, orNull: true });

const normalizeProperties = (properties) =>
  Object.fromEntries(
    Object.keys(properties)
      .sort()
      .map((key) => [key, normalize(properties[key])]),
  );

const same = (left, right) => JSON.stringify(normalize(left)) === JSON.stringify(normalize(right));

const withoutConstraints = (value) => {
  if (Array.isArray(value)) {
    return value.map(withoutConstraints);
  }
  if (!isObject(value)) {
    return value;
  }
  return Object.fromEntries(
    Object.entries(value)
      .filter(([key]) => !CONSTRAINT_KEYS.has(key))
      .map(([key, child]) => [key, withoutConstraints(child)]),
  );
};

const sameType = (left, right) =>
  JSON.stringify(withoutConstraints(normalize(left))) === JSON.stringify(withoutConstraints(normalize(right)));

const fieldChange = (before, after) => {
  if (!sameType(before, after)) {
    const [previous, current] = [normalize(before), normalize(after)];
    if (!previous.orNull && current.orNull && sameType({ ...before, nullable: true }, after)) {
      return 'field-can-now-be-null';
    }
    if (previous.orNull && !current.orNull && sameType(before, { ...after, nullable: true })) {
      return 'field-no-longer-null';
    }
    return 'field-type-changed';
  }
  return 'field-rules-changed';
};

const directRefs = (value, found = new Set()) => {
  if (Array.isArray(value)) {
    for (const item of value) {
      directRefs(item, found);
    }
  } else if (isObject(value)) {
    if (typeof value.$ref === 'string') {
      found.add(value.$ref.split('/').pop());
    }
    for (const child of Object.values(value)) {
      directRefs(child, found);
    }
  }
  return found;
};

const reachableSchemas = (spec, value) => {
  const schemas = spec.components?.schemas ?? {};
  const seen = new Set();
  const queue = [...directRefs(value)];
  while (queue.length > 0) {
    const name = queue.pop();
    if (seen.has(name)) {
      continue;
    }
    seen.add(name);
    queue.push(...directRefs(schemas[name]));
  }
  return seen;
};

export const listOperations = (spec) => {
  const operations = new Map();
  for (const [path, item] of Object.entries(spec.paths ?? {})) {
    for (const method of METHODS) {
      const operation = item[method];
      if (operation) {
        operations.set(operation.operationId, { id: operation.operationId, method: method.toUpperCase(), path, operation });
      }
    }
  }
  return operations;
};

export const diffSchema = (before, after) => {
  const changes = [];
  const oldEnum = before.enum ?? [];
  const newEnum = after.enum ?? [];
  for (const value of newEnum.filter((value) => !oldEnum.includes(value))) {
    changes.push({ kind: 'value-added', name: String(value) });
  }
  for (const value of oldEnum.filter((value) => !newEnum.includes(value))) {
    changes.push({ kind: 'value-removed', name: String(value) });
  }
  const oldProperties = before.properties ?? {};
  const newProperties = after.properties ?? {};
  const oldRequired = new Set(before.required);
  const newRequired = new Set(after.required);
  for (const name of Object.keys(newProperties)) {
    if (!(name in oldProperties)) {
      changes.push({ kind: newRequired.has(name) ? 'required-field-added' : 'optional-field-added', name });
    } else if (!same(oldProperties[name], newProperties[name])) {
      changes.push({ kind: fieldChange(oldProperties[name], newProperties[name]), name });
    } else if (oldRequired.has(name) !== newRequired.has(name)) {
      changes.push({ kind: newRequired.has(name) ? 'field-now-required' : 'field-now-optional', name });
    }
  }
  for (const name of Object.keys(oldProperties).filter((name) => !(name in newProperties))) {
    changes.push({ kind: 'field-removed', name });
  }
  const rest = ({ enum: _enum, properties: _properties, required: _required, ...other }) => other;
  if (!same(rest(before), rest(after))) {
    changes.push({ kind: 'definition-changed', name: '' });
  }
  return changes;
};

const RESPONSE_RISKS = new Set([
  'required-field-added',
  'field-now-required',
  'field-type-changed',
  'field-no-longer-null',
  'definition-changed',
]);
const REQUEST_RISKS = new Set([
  'value-added',
  'field-type-changed',
  'field-can-now-be-null',
  'field-rules-changed',
  'field-now-optional',
  'definition-changed',
]);

const schemaChanges = (before, after) => {
  const changed = new Map();
  for (const [name, schema] of Object.entries(after.components?.schemas ?? {})) {
    const previous = before.components?.schemas?.[name];
    if (!previous) {
      changed.set(name, [{ kind: 'schema-added', name: '' }]);
      continue;
    }
    const changes = diffSchema(previous, schema);
    if (changes.length > 0) {
      changed.set(name, changes);
    }
  }
  return changed;
};

export const diffContract = (before, after) => {
  const oldOperations = listOperations(before);
  const newOperations = listOperations(after);
  const schemas = schemaChanges(before, after);
  const added = [...newOperations.values()].filter(({ id }) => !oldOperations.has(id));
  const removed = [...oldOperations.values()].filter(({ id }) => !newOperations.has(id));
  const changed = [];

  for (const current of newOperations.values()) {
    const previous = oldOperations.get(current.id);
    if (!previous) {
      continue;
    }
    const request = { parameters: current.operation.parameters, requestBody: current.operation.requestBody };
    const details = [];
    if (previous.path !== current.path || previous.method !== current.method) {
      details.push({ side: 'request', schema: 'address', kind: 'moved', name: `${previous.method} ${previous.path}`, risk: true });
    }
    if (!same(previous.operation.parameters ?? [], current.operation.parameters ?? [])) {
      details.push({ side: 'request', schema: 'parameters', kind: 'changed', name: '', risk: true });
    }
    for (const [side, value, risks] of [
      ['request', request, REQUEST_RISKS],
      ['response', current.operation.responses, RESPONSE_RISKS],
    ]) {
      for (const schema of [...reachableSchemas(after, value)].filter((name) => schemas.has(name)).sort()) {
        for (const change of schemas.get(schema)) {
          details.push({ side, schema, ...change, risk: risks.has(change.kind) });
        }
      }
    }
    const shape = ({ operation }) => ({ requestBody: operation.requestBody, responses: operation.responses });
    if (!same(shape(previous), shape(current))) {
      details.push({ side: 'request or response', schema: 'body', kind: 'changed', name: '', risk: true });
    }
    if (details.length > 0) {
      changed.push({ ...current, details });
    }
  }

  return { added, removed, changed, schemas };
};

const escapeRegex = (text) => text.replaceAll(/[$()*+.?[\\\]^{|}]/g, String.raw`\$&`);

export const operationsUsedBy = (spec, source) => {
  const calls = new Set([...source.matchAll(/\b([A-Za-z]\w+?)(?:WithHttpInfo)?\(/g)].map((match) => match[1]));
  const used = new Set();
  for (const { id, path } of listOperations(spec).values()) {
    const pattern = path
      .split('/')
      .map((part) => (part.startsWith('{') ? String.raw`[^/"'\s]+` : escapeRegex(part)))
      .join('/');
    if (calls.has(id) || new RegExp(`${pattern}["'?]`).test(source)) {
      used.add(id);
    }
  }
  return used;
};
