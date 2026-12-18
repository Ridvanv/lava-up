/**
 * `pnpm desktop:dev`: waits until the web app answers (the Docker stack on :3000), builds main and
 * preload in watch mode and starts Electron. Rebuilt main code restarts Electron.
 */
import { spawn, type ChildProcess } from 'node:child_process';
import { createRequire } from 'node:module';
import { context } from 'esbuild';
import { builds } from './build-config.ts';

const appUrl = process.env['LAVAUP_APP_URL'] ?? 'http://localhost:3000';
const electronBinary = createRequire(import.meta.url)('electron') as unknown as string;

async function waitForApp(timeoutMs = 20 * 60_000): Promise<void> {
	const started = Date.now();
	let announced = false;
	while (Date.now() - started < timeoutMs) {
		try {
			const response = await fetch(new URL('/healthz', appUrl));
			if (response.ok) return;
		} catch {
			// not up yet
		}
		if (!announced) {
			console.log(`[desktop] waiting for ${appUrl} (start it with: pnpm stack:up)…`);
			announced = true;
		}
		await new Promise((resolve) => setTimeout(resolve, 2000));
	}
	throw new Error(`${appUrl} did not come up`);
}

let electron: ChildProcess | null = null;
let restarting = false;

function startElectron(): void {
	electron = spawn(electronBinary, ['.'], {
		stdio: 'inherit',
		env: { ...process.env, LAVAUP_APP_URL: appUrl }
	});
	electron.on('exit', (code) => {
		if (restarting) return;
		process.exit(code ?? 0); // closing the window ends `pnpm desktop:dev`
	});
}

function restartElectron(): void {
	if (electron === null) return startElectron();
	restarting = true;
	electron.once('exit', () => {
		restarting = false;
		startElectron();
	});
	electron.kill();
}

await waitForApp();
let ready = 0;
for (const options of builds) {
	const ctx = await context({
		...options,
		plugins: [
			{
				name: 'restart-electron',
				setup(build) {
					build.onEnd((result) => {
						if (result.errors.length > 0) return;
						if (ready < builds.length) {
							ready += 1;
							if (ready === builds.length) startElectron();
						} else {
							restartElectron();
						}
					});
				}
			}
		]
	});
	await ctx.watch();
}
