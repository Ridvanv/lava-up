import { redirect } from '@sveltejs/kit';
import { DEMO_LOGIN_EMAIL, DEMO_LOGIN_PASSWORD } from '$app/env/private';
import { PUBLIC_DEMO_LOGIN } from '$app/env/public';
import { safeRedirectTarget } from '#lib/navigation/safe-redirect.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals, url }) => {
	// Signed-in visitors never see the login form.
	if (locals.me !== null) redirect(303, safeRedirectTarget(url.searchParams.get('to')));

	// D12: development only. Production never sets PUBLIC_DEMO_LOGIN.
	const demo =
		PUBLIC_DEMO_LOGIN && DEMO_LOGIN_EMAIL !== undefined && DEMO_LOGIN_PASSWORD !== undefined
			? { email: DEMO_LOGIN_EMAIL, password: DEMO_LOGIN_PASSWORD }
			: null;

	return { demo };
};
