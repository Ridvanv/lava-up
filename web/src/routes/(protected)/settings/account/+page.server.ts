import type { PageServerLoad } from './$types';

/** The signed-in user's own account: push preference and devices (the rest is in `me`). */
export const load: PageServerLoad = async ({ locals }) => {
	const api = locals.api.api;
	const [preference, devices] = await Promise.all([
		api.push.getPreference().catch(() => null),
		api.push.listDevices().catch(() => [])
	]);

	return { preference, devices };
};
