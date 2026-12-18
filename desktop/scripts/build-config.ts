import type { BuildOptions } from 'esbuild';

/** Main and preload bundles (plan 17.4: "a small esbuild build"). CommonJS: sandboxed preloads need it. */
export const builds: BuildOptions[] = [
	{ entryPoints: ['src/main/index.ts'], outfile: 'dist/main/index.cjs' },
	{ entryPoints: ['src/preload/index.ts'], outfile: 'dist/preload/index.cjs' }
].map((entry) => ({
	...entry,
	bundle: true,
	platform: 'node',
	format: 'cjs',
	target: 'node22',
	external: ['electron'],
	sourcemap: true,
	logLevel: 'info'
}));
