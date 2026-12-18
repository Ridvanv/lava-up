import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/** Integration state for admins (users.manage); secrets come back as hints only. */
export const load: PageServerLoad = async ({ locals, depends }) => {
	if (!(locals.me?.permissions.includes('users.manage') ?? false))
		error(403, 'Integrations are for admins.');
	depends('settings:integrations');

	return { integrations: await locals.api.api.settings.integrations() };
};
