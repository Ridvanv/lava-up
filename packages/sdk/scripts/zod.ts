import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const exportsOf = (source: string, pattern: RegExp): Set<string> =>
  new Set([...source.matchAll(pattern)].map((match) => match[1] ?? ''));

export function tightenZod(restDir: string): void {
  const file = join(restDir, 'zod.gen.ts');
  let source = readFileSync(file, 'utf8');
  const recursive = exportsOf(source, /z\.lazy\(\(\): any => (z\w+)\)/gu);
  for (const schema of recursive) {
    source = source
      .replace(`export const ${schema} = `, `export const ${schema}: z.ZodType<${schema.slice(1)}> = `)
      .replaceAll(`z.lazy((): any => ${schema})`, `z.lazy(() => ${schema})`);
  }
  if (recursive.size > 0) {
    const names = [...recursive].map((schema) => schema.slice(1)).sort();
    source = source.replace("import * as z from 'zod';", `import * as z from 'zod';\n\nimport type { ${names.join(', ')} } from './types.gen.ts';`);
  }
  source = source.replaceAll('.optional()', '.exactOptional()').replaceAll('.nullish()', '.nullable().exactOptional()');
  if (source.includes(': any')) {
    throw new Error('zod.gen.ts still contains an `any`');
  }
  writeFileSync(file, source);
}

export function schemaChecks(restDir: string): void {
  const zod = readFileSync(join(restDir, 'zod.gen.ts'), 'utf8');
  const types = readFileSync(join(restDir, 'types.gen.ts'), 'utf8');
  const schemas = exportsOf(zod, /^export const z(\w+)/gmu);
  const typeNames = exportsOf(types, /^export type (\w+) =/gmu);
  const binary = (name: string): boolean =>
    new RegExp(`export type ${name}s = \\{[^}]*\\bBlob\\b`, 'u').test(types);
  const names = [...schemas].filter((name) => typeNames.has(name) && !binary(name)).sort();
  const lines = [
    "import type { z } from 'zod';",
    '',
    "import type * as T from './types.gen.ts';",
    "import type * as Z from './zod.gen.ts';",
    '',
    'type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;',
    'type Assert<Condition extends true> = Condition;',
    '',
    'export type SchemaChecks = [',
    ...names.map((name) => `  Assert<Same<z.output<typeof Z.z${name}>, T.${name}>>,`),
    '];',
    '',
  ];
  writeFileSync(join(restDir, 'schema-checks.gen.ts'), lines.join('\n'));
}
