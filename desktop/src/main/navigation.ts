/** Navigation rules for the app window. Pure functions, unit-tested. */

/** Only the app's own origin may load inside the window. */
export function isAppUrl(url: string, appOrigin: string): boolean {
	try {
		return new URL(url).origin === appOrigin;
	} catch {
		return false;
	}
}

/** Links leaving the app open in the system browser, and only over https. */
export function isSafeExternalUrl(url: string): boolean {
	try {
		return new URL(url).protocol === 'https:';
	} catch {
		return false;
	}
}

/**
 * The URL the shell loads. Packaged builds require https; development allows exactly
 * http://localhost:3000 (the Docker proxy) or another http://localhost port.
 */
export function resolveAppUrl(raw: string | undefined, isPackaged: boolean): URL {
	const url = new URL(raw ?? 'http://localhost:3000');
	const isLocalHttp = url.protocol === 'http:' && url.hostname === 'localhost';
	if (url.protocol !== 'https:' && !(isLocalHttp && !isPackaged)) {
		throw new Error(`Refusing to load ${url.origin}: the desktop app needs https (http://localhost in development).`);
	}
	return url;
}
