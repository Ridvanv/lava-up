import { join } from 'node:path';

import { defineConfig } from '@hey-api/openapi-ts';

const target = process.env['SDK_GENERATE_TARGET'] ?? '.';

export default defineConfig({
  input: process.env['SDK_GENERATE_INPUT'] ?? join(target, 'openapi/openapi.json'),
  output: { path: join(target, 'src/generated/rest'), entryFile: false, module: { extension: '.ts' } },
  plugins: ['@hey-api/typescript', { name: 'zod', metadata: false }],
});
