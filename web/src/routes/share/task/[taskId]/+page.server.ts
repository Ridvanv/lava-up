import { error, redirect } from '@sveltejs/kit';
import { isApiError } from '@lavaup/sdk';
import { schemas } from '@lavaup/sdk/rest';
import { loginUrl } from '#lib/navigation/safe-redirect.js';
import type { PageServerLoad } from './$types';

/**
 * A task someone shared (ClickUp's "Share" → public link or invite by email). With `?token=` anyone can read
 * it; without one, the signed-in person it was shared with reads it. Read-only either way.
 */
export const load: PageServerLoad = async ({ locals, params, url }) => {
	const token = url.searchParams.get('token');
	const resource = { resource_type: 'task', resource_id: params.taskId } as const;

	if (token === null && locals.me === null) redirect(303, loginUrl(url));
	try {
		const shared =
			token === null
				? await locals.api.api.sharing.viewGranted(resource)
				: await locals.api.api.sharing.viewPublic({ ...resource, token });
		const task = schemas.zTaskResponse.safeParse(shared.resource);

		if (!task.success) error(404, 'This share link no longer works.');

		return { task: task.data };
	} catch (cause) {
		if (isApiError(cause)) error(404, 'This share link no longer works.');
		throw cause;
	}
};
