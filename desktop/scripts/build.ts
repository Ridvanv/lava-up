import { build } from 'esbuild';
import { builds } from './build-config.ts';

await Promise.all(builds.map((options) => build(options)));
