import { error, redirect } from '@sveltejs/kit';
import { isApiError } from '@lavaup/sdk';
import { schemas } from '@lavaup/sdk/rest';
import { loginUrl } from '#lib/navigation/safe-redirect.js';
import type { PageServerLoad } from './$types';

/**
 * A doc page someone shared (Share → public link or invite by email), with its live subpages in tree
 * order; never the rest of the doc. With `?token=` anyone can read it; without one, the signed-in person
 * it was shared with reads it. Read-only.
 */
export const load: PageServerLoad = async ({ locals, params, url }) => {
	const token = url.searchParams.get('token');
	const resource = { resource_type: 'doc_page', resource_id: params.pageId } as const;

	if (token === null && locals.me === null) redirect(303, loginUrl(url));
	try {
		const shared =
			token === null
				? await locals.api.api.sharing.viewGranted(resource)
				: await locals.api.api.sharing.viewPublic({ ...resource, token });
		const doc = schemas.zSharedDocResponse.safeParse(shared.resource);

		if (!doc.success || doc.data.pages.length === 0) error(404, 'This share link no longer works.');

		return { doc: doc.data.doc, pages: doc.data.pages };
	} catch (cause) {
		if (isApiError(cause)) error(404, 'This share link no longer works.');
		throw cause;
	}
};
