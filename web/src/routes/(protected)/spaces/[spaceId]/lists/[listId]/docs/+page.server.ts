import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type { DocResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** A project's (list's) Docs page: its own docs and each of its sprints' docs, newest first. */
export const load: PageServerLoad = async ({ locals, params, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const folder =
		space.folders.find((item) => item.lists.some((list) => list.id === params.listId)) ?? null;
	const list = [...space.lists, ...space.folders.flatMap((item) => item.lists)].find(
		(item) => item.id === params.listId
	);

	if (list === undefined) error(404, 'List not found');
	const docs: DocResponse[] = [];

	for await (const doc of paginate((cursor) =>
		api.docs.listWorkspacesDocs(space.id, {
			group_id: list.id,
			limit: 100,
			...(cursor === undefined ? {} : { cursor })
		})
	))
		docs.push(doc);

	docs.sort((left, right) => right.updated_at.localeCompare(left.updated_at));

	return {
		space: { id: space.id, name: space.name },
		folder: folder === null ? null : { id: folder.id, name: folder.name },
		list: { id: list.id, name: list.name },
		sprints: list.sprints.map((sprint) => ({
			id: sprint.id,
			name: sprint.name,
			status: sprint.status
		})),
		docs
	};
};
