import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type { DocResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/**
 * A space's Docs page: the space's own docs and its folders' docs, newest first, and its projects
 * (lists), each with its own Docs page.
 */
export const load: PageServerLoad = async ({ locals, params, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const folders = space.folders.map((folder) => ({ id: folder.id, name: folder.name }));
	const lists = [
		...space.folders.flatMap((folder) =>
			folder.lists.map((list) => ({ list, folder: folder.name }))
		),
		...space.lists.map((list) => ({ list, folder: null }))
	].map(({ list, folder }) => ({
		id: list.id,
		name: list.name,
		folder,
		sprints: list.sprints.length
	}));
	const docs: DocResponse[] = [];

	for await (const doc of paginate((cursor) =>
		api.docs.listWorkspacesDocs(space.id, {
			limit: 100,
			...(cursor === undefined ? {} : { cursor })
		})
	))
		docs.push(doc);

	docs.sort((left, right) => right.updated_at.localeCompare(left.updated_at));

	return { space: { id: space.id, name: space.name }, folders, lists, docs };
};
