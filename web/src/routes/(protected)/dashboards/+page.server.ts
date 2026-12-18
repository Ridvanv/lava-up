import type { DashboardResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** Every dashboard the user can open, across their spaces. */
export const load: PageServerLoad = async ({ locals, parent, depends }) => {
	depends('dashboards');
	const api = locals.api.api;
	const { spaces } = await parent();
	const perSpace = await Promise.all(
		spaces.map(async (space) => {
			const found: DashboardResponse[] = await api.dashboards.list(space.id).catch(() => []);

			return found
				.filter((dashboard) => dashboard.archived_at === null)
				.map((dashboard) => ({ ...dashboard, spaceName: space.name }));
		})
	);

	return {
		dashboards: perSpace
			.flat()
			.sort((left, right) => right.updated_at.localeCompare(left.updated_at)),
		spaces: spaces.map((space) => ({
			id: space.id,
			name: space.name,
			lists: [...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map((list) => ({
				id: list.id,
				name: list.name
			}))
		}))
	};
};
