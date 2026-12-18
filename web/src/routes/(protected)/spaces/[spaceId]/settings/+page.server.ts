import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/** A space's settings: the statuses and custom fields of all its lists, managed together. */
export const load: PageServerLoad = async ({ locals, params, parent, depends }) => {
	depends('space:settings');
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
	const [statuses, fields] = await Promise.all([
		api.statuses.spaceList(space.id),
		api.fields.spaceList(space.id)
	]);

	return {
		space: {
			id: space.id,
			name: space.name,
			isTeam: space.isTeam,
			planningGroupId: space.planningGroupId
		},
		lists: lists.map((list) => ({ id: list.id, name: list.name })),
		statuses,
		fields
	};
};
