import { redirect } from '@sveltejs/kit';
import { SIGNED_IN_HOME } from '#lib/navigation/safe-redirect.js';
import type { PageServerLoad } from './$types';

/** `/` has no page: the login screen is the landing page. */
export const load: PageServerLoad = ({ locals }) => {
	redirect(303, locals.me === null ? '/login' : SIGNED_IN_HOME);
};
