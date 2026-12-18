import { redirect } from '@sveltejs/kit';
import { loginUrl } from '#lib/navigation/safe-redirect.js';
import { loadSpaceTree } from '#lib/server/space-tree.js';
import type { LayoutServerLoad } from './$types';

/**
 * Every page under (protected) needs a signed-in user, plus the sidebar tree.
 * An expired session was already renewed in hooks.server.ts; null here means the login has ended.
 */
export const load: LayoutServerLoad = async ({ locals, url }) => {
	if (locals.me === null)
		redirect(303, loginUrl(url, locals.sessionEnded ? 'session_ended' : undefined));

	const [spaces, profile] = await Promise.all([
		loadSpaceTree(locals.api, locals.me.workspaces),
		// The switcher's name and colour; the app works with the default if this fails.
		locals.api.api.settings.profile().catch(() => null)
	]);

	return { me: locals.me, spaces, profile };
};
