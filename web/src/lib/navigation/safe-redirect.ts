/** The default page for a signed-in user. */
export const SIGNED_IN_HOME = '/dashboard';

/**
 * Accepts only a same-origin relative path ("/x", not "//x" or "/\\x"); anything else falls back.
 * Used for every `to` query parameter so a link can never send the user to another site.
 */
export function safeRedirectTarget(
	to: string | null | undefined,
	fallback = SIGNED_IN_HOME
): string {
	if (to === null || to === undefined || to === '') return fallback;
	if (!to.startsWith('/') || to.startsWith('//') || to.startsWith('/\\')) return fallback;

	return to;
}

/** `/login?to=…` for the current location. */
export function loginUrl(
	url: { readonly pathname: string; readonly search: string },
	reason?: 'session_ended' | 'logged_out'
): string {
	const params = new URLSearchParams({ to: url.pathname + url.search });

	if (reason !== undefined) params.set('reason', reason);

	return `/login?${params.toString()}`;
}
