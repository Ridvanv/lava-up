import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/** A list's settings: its statuses and custom fields, active and archived. */
export const load: PageServerLoad = async ({ locals, params, parent, depends }) => {
	depends('list:settings');
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
	const list =
		lists.find((item) => item.id === params.listId) ??
		(space.planningGroupId === params.listId
			? { id: params.listId, name: 'Planning', key: 'PLAN' }
			: undefined);

	if (list === undefined) error(404, 'List not found');
	const [statuses, archivedStatuses, fields, archivedFields] = await Promise.all([
		api.statuses.list(list.id),
		api.statuses.list(list.id, { archived: true }),
		api.fields.list(list.id),
		api.fields.list(list.id, { archived: true })
	]);

	return {
		space: { id: space.id, name: space.name, isTeam: space.isTeam },
		list: { id: list.id, name: list.name, key: list.key },
		statuses: statuses.items.filter((status) => status.archived_at === null),
		archivedStatuses: archivedStatuses.items.filter((status) => status.archived_at !== null),
		fields: fields.items.filter((field) => field.archived_at === null),
		archivedFields: archivedFields.items.filter((field) => field.archived_at !== null)
	};
};
