import { error } from '@sveltejs/kit';
import { isApiError, paginate } from '@lavaup/sdk';
import type { PageResponse, PageRowResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/**
 * A doc with its top-level pages and the open page (`?page=`, else the first). The open page's
 * ancestors come along, so the tree opens down to it.
 */
export const load: PageServerLoad = async ({ locals, params, parent, url }) => {
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	try {
		const doc = await api.docs.getDocs(params.docId);
		const pages: PageRowResponse[] = [];

		for await (const row of paginate((cursor) =>
			api.docs.children(doc.id, { limit: 100, ...(cursor === undefined ? {} : { cursor }) })
		))
			pages.push(row);

		const pageId = url.searchParams.get('page') ?? pages[0]?.id ?? null;
		const page = pageId === null ? null : await openPage(api, pageId, doc.id);
		const ancestors: string[] = [];

		for (let id = page?.parent_page_id ?? null; id !== null;) {
			ancestors.unshift(id);
			id = (await api.docs.getPages(id)).parent_page_id;
		}
		// Newest first: the last editor, and everyone who worked on the page (the oldest is its creator).
		const revisions =
			page === null ? [] : (await api.docs.listPagesRevisions(page.id, { limit: 100 })).items;
		const lastEdit = revisions[0];
		const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
		const list = lists.find((item) => item.id === doc.group_id) ?? null;
		const folder = space.folders.find((item) => item.id === doc.folder_id);

		return {
			space: { id: space.id, name: space.name },
			list: list === null ? null : { id: list.id, name: list.name },
			sprint: list?.sprints.find((sprint) => sprint.id === doc.sprint_id) ?? null,
			folder: folder === undefined ? null : { id: folder.id, name: folder.name },
			doc,
			pages,
			page,
			ancestors,
			lastEditor: lastEdit?.author_name ?? null,
			contributors: contributorsOf(revisions)
		};
	} catch (cause) {
		if (isApiError(cause, 'not_found') || isApiError(cause, 'forbidden'))
			error(404, 'Doc not found');
		throw cause;
	}
};

/** The page, if it is a live page of this doc (an old link to an archived page opens the doc). */
async function openPage(
	api: App.Locals['api']['api'],
	pageId: string,
	docId: string
): Promise<PageResponse | null> {
	try {
		const page = await api.docs.getPages(pageId);

		return page.doc_id === docId && !page.archived ? page : null;
	} catch (cause) {
		if (isApiError(cause, 'not_found')) return null;
		throw cause;
	}
}

/** The page's creator first, then everyone else who edited it, most recent first. */
function contributorsOf(
	revisions: readonly { author_id: string | null; author_name: string | null; version: number }[]
): { id: string; name: string; creator: boolean }[] {
	const people = new Map<string, { id: string; name: string; creator: boolean }>();
	const creator = revisions.at(-1);

	// Only the first version's author created it (with over 100 versions it is out of reach).
	if (creator?.version === 1 && creator.author_id !== null && creator.author_name !== null)
		people.set(creator.author_id, {
			id: creator.author_id,
			name: creator.author_name,
			creator: true
		});
	for (const revision of revisions)
		if (
			revision.author_id !== null &&
			revision.author_name !== null &&
			!people.has(revision.author_id)
		)
			people.set(revision.author_id, {
				id: revision.author_id,
				name: revision.author_name,
				creator: false
			});

	return [...people.values()];
}
