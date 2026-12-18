import type { RequestHandler } from './$types';

/** Container health: "Node is serving". Never touches the backend. */
export const GET: RequestHandler = () =>
	new Response('ok', { headers: { 'cache-control': 'no-store' } });
