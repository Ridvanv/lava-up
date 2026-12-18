import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/** One dashboard: its widgets, their computed data, and the space's lists and sprints for new widgets. */
export const load: PageServerLoad = async ({ locals, params, parent, depends }) => {
	depends('dashboard');
	const api = locals.api.api;
	const [{ spaces }, dashboard, data] = await Promise.all([
		parent(),
		api.dashboards.get(params.dashboardId).catch(() => null),
		api.dashboards.dashboardData(params.dashboardId).catch(() => null)
	]);

	if (dashboard === null) error(404, 'Dashboard not found');
	const space = spaces.find((item) => item.id === dashboard.workspace_id);
	const lists =
		space === undefined ? [] : [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];

	return {
		dashboard,
		widgetData: data?.widgets ?? [],
		spaceName: space?.name ?? 'Space',
		lists: lists.map((list) => ({
			id: list.id,
			name: list.name,
			sprints: list.sprints.map((sprint) => ({ id: sprint.id, name: sprint.name }))
		}))
	};
};
