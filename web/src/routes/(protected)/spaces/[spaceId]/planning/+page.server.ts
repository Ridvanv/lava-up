import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/**
 * The company-wide planning (month overview + capacity). It lives only in the team space; every
 * other space 404s here. `?q=` searches the month view's tasks on the server; the capacity view
 * always counts every task.
 */
export const load: PageServerLoad = async ({ locals, params, parent, url }) => {
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined || !space.isTeam || space.planningGroupId === null)
		error(404, 'Planning not found');
	const api = locals.api.api;
	const query =
		url.searchParams.get('view') === 'capacity' ? '' : (url.searchParams.get('q') ?? '').trim();
	const [planning, statuses, fields] = await Promise.all([
		api.workspaces.getWorkspacesPlanning(space.id, query === '' ? undefined : { q: query }),
		api.statuses.list(space.planningGroupId),
		api.fields.list(space.planningGroupId)
	]);

	return {
		space: { id: space.id, name: space.name },
		planning,
		query,
		statuses: statuses.items,
		fields: fields.items,
		spaces: spaces.filter((item) => !item.isTeam)
	};
};
