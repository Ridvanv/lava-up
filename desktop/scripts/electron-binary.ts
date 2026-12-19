/**
 * The Electron binary to run unpackaged. On macOS the Dock and menu bar take the name and icon from the
 * app bundle, so Electron.app would show up as "Electron": this keeps a copy, `.dev-app/Lava Up.app`,
 * renamed and given our icon, re-made when the Electron version changes. Elsewhere it is Electron as-is.
 */
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, rmSync, writeFileSync, mkdirSync, copyFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';

const APP_NAME = 'Lava Up';
const desktopDir = path.join(import.meta.dirname, '..');

export function electronBinary(): string {
	const stock = createRequire(import.meta.url)('electron') as unknown as string;
	if (process.platform !== 'darwin') return stock;

	const stockApp = path.resolve(stock, '..', '..', '..'); // …/Electron.app/Contents/MacOS/Electron
	const devDir = path.join(desktopDir, '.dev-app');
	const devApp = path.join(devDir, `${APP_NAME}.app`);
	const binary = path.join(devApp, 'Contents', 'MacOS', 'Electron');
	const stamp = path.join(devDir, 'stamp');
	const icon = path.join(desktopDir, 'static', 'icon', 'icon.icns');
	const want = `${readFileSync(path.join(stockApp, 'Contents', 'Info.plist'), 'utf8').length}:${readFileSync(icon).length}:${stockApp}`;

	if (existsSync(binary) && existsSync(stamp) && readFileSync(stamp, 'utf8') === want) return binary;

	rmSync(devDir, { recursive: true, force: true });
	mkdirSync(devDir, { recursive: true });
	execFileSync('ditto', [stockApp, devApp]);
	const plist = path.join(devApp, 'Contents', 'Info.plist');
	const setKey = (key: string, value: string): void => {
		try {
			execFileSync('/usr/libexec/PlistBuddy', ['-c', `Set :${key} ${value}`, plist], { stdio: 'ignore' });
		} catch {
			execFileSync('/usr/libexec/PlistBuddy', ['-c', `Add :${key} string ${value}`, plist]);
		}
	};
	setKey('CFBundleName', APP_NAME);
	setKey('CFBundleDisplayName', APP_NAME);
	setKey('CFBundleIdentifier', 'app.lavaup.dev');
	copyFileSync(icon, path.join(devApp, 'Contents', 'Resources', 'electron.icns'));
	// Editing Info.plist breaks the bundle's signature; macOS will not start it until it is re-signed.
	execFileSync('codesign', ['--force', '--deep', '--sign', '-', devApp], { stdio: 'ignore' });
	writeFileSync(stamp, want);
	return binary;
}
