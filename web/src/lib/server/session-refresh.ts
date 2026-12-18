import { API_INTERNAL_URL } from '$app/env/private';
import type { RequestEvent } from '@sveltejs/kit';

/** Secure (`__Host-`) names in production, plain names over http://localhost (COOKIE_SECURE=false). */
const REFRESH_COOKIES = ['__Host-lavaup_refresh', 'lavaup_refresh'] as const;
const CSRF_COOKIES = ['__Host-lavaup_csrf', 'lavaup_csrf'] as const;
const CSRF_HEADER = 'X-CSRF-Token';

/**
 * A page load fires several server requests at once (the page and its data). They all carry the same
 * refresh token, which works only once, so they share one refresh for a few seconds.
 */
const SHARE_REFRESH_MS = 10_000;
const pendingRefreshes = new Map<string, Promise<readonly string[] | null>>();

export function hasRefreshCookie(event: RequestEvent): boolean {
	return firstCookie(event, REFRESH_COOKIES) !== null;
}

/**
 * Renews an expired session on the server, so the visitor never sees it happen.
 * Returns the backend's `Set-Cookie` headers, or null when the login has ended.
 */
export function refreshSession(event: RequestEvent): Promise<readonly string[] | null> {
	const refreshToken = firstCookie(event, REFRESH_COOKIES);
	const csrfToken = firstCookie(event, CSRF_COOKIES);

	if (refreshToken === null || csrfToken === null) return Promise.resolve(null);

	const shared = pendingRefreshes.get(refreshToken);

	if (shared !== undefined) return shared;

	const pending = requestRefresh(event, csrfToken);

	pendingRefreshes.set(refreshToken, pending);
	setTimeout(() => pendingRefreshes.delete(refreshToken), SHARE_REFRESH_MS);

	return pending;
}

async function requestRefresh(
	event: RequestEvent,
	csrfToken: string
): Promise<readonly string[] | null> {
	const headers = new Headers({
		'Content-Type': 'application/json',
		Origin: event.url.origin,
		'X-Forwarded-For': event.getClientAddress(),
		[CSRF_HEADER]: csrfToken
	});
	const cookieHeader = event.request.headers.get('cookie');
	const userAgent = event.request.headers.get('user-agent');

	if (cookieHeader !== null) headers.set('Cookie', cookieHeader);
	if (userAgent !== null) headers.set('User-Agent', userAgent);

	const response = await fetch(`${API_INTERNAL_URL}/api/v1/auth/refresh`, {
		method: 'POST',
		headers,
		body: '{}'
	});

	if (!response.ok) return null;

	return response.headers.getSetCookie();
}

/** The request's `Cookie` header with the freshly issued cookies swapped in, for the rest of this request. */
export function withRenewedCookies(
	cookieHeader: string | null,
	setCookies: readonly string[]
): string {
	const cookies = new Map<string, string>();

	for (const part of (cookieHeader ?? '').split(';')) {
		const separator = part.indexOf('=');

		if (separator > 0)
			cookies.set(part.slice(0, separator).trim(), part.slice(separator + 1).trim());
	}

	for (const setCookie of setCookies) {
		const pair = setCookie.split(';', 1)[0] ?? '';
		const separator = pair.indexOf('=');

		if (separator > 0)
			cookies.set(pair.slice(0, separator).trim(), pair.slice(separator + 1).trim());
	}

	return [...cookies].map(([name, value]) => `${name}=${value}`).join('; ');
}

/**
 * Until 2026-11 the refresh cookie lived at `/api/v1/auth`. Browsers that signed in before then still
 * hold it there, and would send it next to the new one to the refresh endpoint, so it is expired.
 */
export const LEGACY_REFRESH_COOKIES: readonly string[] = [
	'__Secure-lavaup_refresh=; Path=/api/v1/auth; Max-Age=0; HttpOnly; Secure; SameSite=Strict',
	'lavaup_refresh=; Path=/api/v1/auth; Max-Age=0; HttpOnly; SameSite=Strict'
];

/** Expires the auth cookies this request still carries, so a dead login stops triggering refreshes. */
export function expiredAuthCookies(event: RequestEvent): string[] {
	return [...REFRESH_COOKIES, ...CSRF_COOKIES]
		.filter((name) => event.cookies.get(name) !== undefined)
		.map((name) => {
			const secure = name.startsWith('__Host-') ? '; Secure' : '';

			return `${name}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax${secure}`;
		});
}

function firstCookie(event: RequestEvent, names: readonly string[]): string | null {
	for (const name of names) {
		const value = event.cookies.get(name);

		if (value !== undefined && value !== '') return value;
	}

	return null;
}
