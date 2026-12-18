import type { Handle } from '@sveltejs/kit/hooks';
import { isApiError, type LavaUpClient } from '@lavaup/sdk';
import type { MeResponse } from '@lavaup/sdk/rest';
import { createServerClient } from '#lib/server/api.js';
import {
	expiredAuthCookies,
	hasRefreshCookie,
	LEGACY_REFRESH_COOKIES,
	refreshSession,
	withRenewedCookies
} from '#lib/server/session-refresh.js';

/** Secure (`__Host-`) name in production, plain name over http://localhost (COOKIE_SECURE=false). */
const SESSION_COOKIES = ['__Host-lavaup_session', 'lavaup_session'] as const;

/**
 * Loads the visitor. The access cookie expires after SESSION_ACCESS_TTL_MINUTES while the refresh cookie
 * (path `/`) lives on, so an expired session is renewed here, on the server, before the page renders.
 */
export const handle: Handle = async ({ event, resolve }) => {
	const cookieHeader = event.request.headers.get('cookie');
	const hasSession = SESSION_COOKIES.some((name) => event.cookies.get(name) !== undefined);
	let setCookies: readonly string[] = [];

	event.locals.api = createServerClient(event, cookieHeader);
	event.locals.me = hasSession ? await loadMe(event.locals.api) : null;
	event.locals.sessionEnded = false;

	if (event.locals.me === null && hasRefreshCookie(event)) {
		const renewed = await refreshSession(event);

		if (renewed === null) {
			event.locals.sessionEnded = true;
			setCookies = [...expiredAuthCookies(event), ...LEGACY_REFRESH_COOKIES];
		} else {
			setCookies = [...renewed, ...LEGACY_REFRESH_COOKIES];
			event.locals.api = createServerClient(event, withRenewedCookies(cookieHeader, renewed));
			event.locals.me = await loadMe(event.locals.api);
		}
	}

	const response = await resolve(event);

	for (const setCookie of setCookies) response.headers.append('set-cookie', setCookie);

	return response;
};

async function loadMe(api: LavaUpClient): Promise<MeResponse | null> {
	try {
		return await api.api.auth.meAuthMe();
	} catch (error) {
		if (isApiError(error, 'unauthenticated')) return null;

		throw error;
	}
}
