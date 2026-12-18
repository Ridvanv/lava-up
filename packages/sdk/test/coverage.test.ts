import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { camel } from '../scripts/resources.ts';
import { isRecord } from '../src/core/json.ts';
import { createResources } from '../src/generated/rest/resources/index.gen.ts';
import type { RestHttp } from '../src/rest/request.ts';

const unused = (): Promise<never> => Promise.reject(new Error('not called'));
const http: RestHttp = { json: unused, empty: unused, binary: unused };

interface Operation {
  readonly operationId: string;
  readonly tags: readonly string[];
}

function operations(): Operation[] {
  const document: unknown = JSON.parse(readFileSync(new URL('../openapi/openapi.json', import.meta.url), 'utf8'));
  const paths = isRecord(document) ? document['paths'] : undefined;
  if (!isRecord(paths)) {
    throw new Error('openapi.json has no paths');
  }
  const found: Operation[] = [];
  for (const item of Object.values(paths).filter(isRecord)) {
    for (const operation of Object.values(item).filter(isRecord)) {
      const operationId = operation['operationId'];
      const tags = operation['tags'];
      const tag: unknown = Array.isArray(tags) ? tags[0] : undefined;
      if (typeof operationId === 'string' && typeof tag === 'string') {
        found.push({ operationId, tags: [tag] });
      }
    }
  }
  return found;
}

describe('REST coverage', () => {
  it('has exactly one method for every OpenAPI operation', () => {
    const resources: Record<string, Record<string, unknown>> = createResources(http);
    const expected = operations().map(({ operationId, tags }) => {
      const tag = tags[0] ?? '';
      const prefix = `${tag.replaceAll('-', '_')}_`;
      return `${camel(tag)}.${camel(operationId.startsWith(prefix) ? operationId.slice(prefix.length) : operationId)}`;
    });
    const actual = Object.entries(resources).flatMap(([tag, methods]) =>
      Object.entries(methods)
        .filter(([, value]) => typeof value === 'function')
        .map(([name]) => `${tag}.${name}`),
    );
    expect(expected.length).toBeGreaterThan(250);
    expect(new Set(expected).size).toBe(expected.length);
    expect(actual.sort()).toEqual(expected.sort());
  });
});
