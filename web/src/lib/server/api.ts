import { API_INTERNAL_URL } from '$app/env/private';
import type { RequestEvent } from '@sveltejs/kit';
import { createLavaUpClient, type LavaUpClient } from '@lavaup/sdk';

/** One SDK client per request: it forwards only this visitor's cookie and never refreshes. */
/** `cookieHeader` is the request's cookies, or the renewed ones after a server-side refresh. */
export function createServerClient(event: RequestEvent, cookieHeader: string | null): LavaUpClient {
	return createLavaUpClient({
		baseUrl: `${API_INTERNAL_URL}/api/v1`,
		fetch: event.fetch,
		auth: {
			kind: 'forwarded-cookie',
			cookieHeader,
			forwardedFor: event.getClientAddress(),
			userAgent: event.request.headers.get('user-agent'),
			origin: event.url.origin
		}
	});
}
