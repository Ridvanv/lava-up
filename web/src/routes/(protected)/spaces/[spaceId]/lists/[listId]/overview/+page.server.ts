import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

/** A list's overview: progress, time, field summaries and finished sprints. `?sprint=` narrows it. */
export const load: PageServerLoad = async ({ locals, params, parent, url }) => {
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const list = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)].find(
		(item) => item.id === params.listId
	);

	if (list === undefined) error(404, 'List not found');
	const sprintId = url.searchParams.get('sprint');
	const sprint = list.sprints.find((item) => item.id === sprintId) ?? null;
	const overview = await locals.api.api.reporting.group(
		list.id,
		sprint === null ? {} : { sprint_id: sprint.id }
	);

	return {
		space: { id: space.id, name: space.name },
		list: { id: list.id, name: list.name, key: list.key },
		sprints: list.sprints.map((item) => ({ id: item.id, name: item.name, status: item.status })),
		sprintId: sprint?.id ?? null,
		overview
	};
};
