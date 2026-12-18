import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

interface Parameter {
  readonly name: string;
  readonly in: string;
  readonly required?: boolean;
}
interface Operation {
  readonly operationId: string;
  readonly tags?: readonly string[];
  readonly parameters?: readonly Parameter[];
  readonly requestBody?: { readonly required?: boolean; readonly content: Readonly<Record<string, unknown>> };
  readonly responses: Readonly<Record<string, { readonly content?: Readonly<Record<string, unknown>> }>>;
}
interface Document {
  readonly paths: Readonly<Record<string, Readonly<Record<string, Operation>>>>;
}

const METHODS = ['get', 'put', 'post', 'delete', 'patch'] as const;
const API_PREFIX = '/api/v1';

const words = (value: string): string[] => value.split(/[^A-Za-z0-9]+/u).filter((word) => word !== '');
const upper = (word: string): string => word.charAt(0).toUpperCase() + word.slice(1);
export const pascal = (value: string): string => words(value).map(upper).join('');
export const camel = (value: string): string => {
  const name = pascal(value);
  return name.charAt(0).toLowerCase() + name.slice(1);
};

function fail(operationId: string, reason: string): never {
  throw new Error(`resource generator: ${operationId}: ${reason}`);
}

function method(
  operation: Operation,
  httpMethod: string,
  path: string,
  tag: string,
  zodExports: ReadonlySet<string>,
): string {
  const id = operation.operationId;
  const name = pascal(id);
  const tagPrefix = `${tag.replaceAll('-', '_')}_`;
  const methodName = camel(id.startsWith(tagPrefix) ? id.slice(tagPrefix.length) : id);
  if (!path.startsWith(API_PREFIX)) {
    fail(id, `path ${path} is outside ${API_PREFIX}`);
  }
  const relative = path.slice(API_PREFIX.length);
  const pathParams = [...relative.matchAll(/\{([^}]+)\}/gu)].map((match) => match[1] ?? fail(id, 'bad path'));
  const queryParams = (operation.parameters ?? []).filter((parameter) => parameter.in === 'query');
  const args: string[] = pathParams.map((param) => `${camel(param)}: ${name}Data['path']['${param}']`);
  const call: string[] = [`operation: '${id}'`, `method: '${httpMethod.toUpperCase()}'`];
  const template = relative.replace(/\{([^}]+)\}/gu, (_match, param: string) => `\${segment(String(${camel(param)}))}`);
  call.push(`path: \`${template}\``);

  const content = Object.keys(operation.requestBody?.content ?? {});
  if (content.length > 1) {
    fail(id, `several request content types: ${content.join(', ')}`);
  }
  if (content[0] === 'application/json') {
    args.push(`body: ${name}Data['body']`);
    call.push(`body: { kind: 'json', value: body }`);
  } else if (content[0] !== undefined) {
    args.push('body: BinaryBody', 'contentType: string');
    call.push(`body: { kind: 'binary', value: body, contentType }`);
  }
  if (queryParams.length > 0) {
    const required = queryParams.some((parameter) => parameter.required === true);
    args.push(required ? `query: NonNullable<${name}Data['query']>` : `query?: ${name}Data['query']`);
    call.push('query');
  }
  args.push('options?: CallOptions');
  call.push('options');

  const success = Object.keys(operation.responses)
    .filter((status) => status.startsWith('2'))
    .sort();
  const first = success[0] ?? fail(id, 'no 2xx response');
  const responseTypes = Object.keys(operation.responses[first]?.content ?? {});
  let kind: string;
  if (responseTypes.length === 0) {
    kind = 'empty';
  } else if (responseTypes.includes('application/json')) {
    const schema = `z${name}Response`;
    if (!zodExports.has(schema)) {
      fail(id, `hey-api produced no ${schema}`);
    }
    kind = 'json';
    call.unshift(`schema: Z.${schema}`);
  } else {
    kind = 'binary';
  }
  return `  ${methodName}: (${args.join(', ')}) =>\n    http.${kind}({ ${call.join(', ')} }),`;
}

export function generateResources(openapiFile: string, restDir: string): void {
  const document: Document = JSON.parse(readFileSync(openapiFile, 'utf8'));
  const zodSource = readFileSync(join(restDir, 'zod.gen.ts'), 'utf8');
  const zodExports = new Set([...zodSource.matchAll(/export const (z\w+)/gu)].map((match) => match[1] ?? ''));
  const byTag = new Map<string, { operation: Operation; httpMethod: string; path: string }[]>();
  for (const path of Object.keys(document.paths).sort()) {
    const item = document.paths[path] ?? {};
    for (const httpMethod of METHODS) {
      const operation = item[httpMethod];
      if (operation === undefined) {
        continue;
      }
      const tag = operation.tags?.[0] ?? fail(operation.operationId, 'no tag');
      byTag.set(tag, [...(byTag.get(tag) ?? []), { operation, httpMethod, path }]);
    }
  }
  const outDir = join(restDir, 'resources');
  mkdirSync(outDir, { recursive: true });
  const tags = [...byTag.keys()].sort();
  for (const tag of tags) {
    const operations = byTag.get(tag) ?? [];
    const types = [...new Set(operations.map(({ operation }) => `${pascal(operation.operationId)}Data`))].sort();
    const usesData = (type: string): boolean =>
      operations.some(({ operation }) => type === `${pascal(operation.operationId)}Data`);
    const body = operations.map(({ operation, httpMethod, path }) =>
      method(operation, httpMethod, path, tag, zodExports),
    );
    const text = body.join('\n');
    const imports = [
      ...(text.includes('segment(') ? [`import { segment } from '../../../core/transport.ts';`] : []),
      `import type { ${text.includes('BinaryBody') ? 'BinaryBody, ' : ''}CallOptions, RestHttp } from '../../../rest/request.ts';`,
      ...(text.includes('Data[')
        ? [
            `import type { ${types.filter((type) => usesData(type) && text.includes(`${type}[`)).join(', ')} } from '../types.gen.ts';`,
          ]
        : []),
      ...(text.includes('Z.') ? [`import * as Z from '../zod.gen.ts';`] : []),
    ];
    const factory = `${camel(tag)}Resource`;
    writeFileSync(
      join(outDir, `${tag}.gen.ts`),
      `${imports.join('\n')}\n\nexport function ${factory}(http: RestHttp) {\n  return {\n${text}\n  };\n}\n`,
    );
  }
  const index = [
    ...tags.map((tag) => `import { ${camel(tag)}Resource } from './${tag}.gen.ts';`),
    `import type { RestHttp } from '../../../rest/request.ts';`,
    '',
    'export function createResources(http: RestHttp) {',
    '  return {',
    ...tags.map((tag) => `    ${camel(tag)}: ${camel(tag)}Resource(http),`),
    '  };',
    '}',
    '',
    'export type Resources = ReturnType<typeof createResources>;',
    '',
  ];
  writeFileSync(join(outDir, 'index.gen.ts'), index.join('\n'));
}
