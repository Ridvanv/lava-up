import { error, redirect } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type { TaskResponse } from '@lavaup/sdk/rest';
import { resolve } from '$app/paths';
import type { PageServerLoad } from './$types';

/** Every list's backlog in the space: top-level tasks in no sprint (`backlog=true`), in parallel. */
export const load: PageServerLoad = async ({ locals, params, parent }) => {
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	// The team space holds planning and docs only: no backlog, sprints or story points.
	if (space.isTeam)
		redirect(307, resolve('/(protected)/spaces/[spaceId]/planning', { spaceId: space.id }));
	const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
	const tasks = await Promise.all(
		lists.map(async (list) => {
			const items: TaskResponse[] = [];
			const pages = paginate((cursor) =>
				locals.api.api.tasks.listGroupsTasks(list.id, {
					backlog: true,
					top_level: true,
					limit: 100,
					...(cursor === undefined ? {} : { cursor })
				})
			);

			for await (const task of pages) items.push(task);

			return items;
		})
	);
	// For "Group by" and the Status options: each list's statuses, dropdown custom fields and epics.
	const [statuses, fields, epics, pointLock] = await Promise.all([
		Promise.all(
			lists.map(
				async (list) => [list.id, (await locals.api.api.statuses.list(list.id)).items] as const
			)
		),
		Promise.all(
			lists.map(async (list) => {
				const page = await locals.api.api.fields.list(list.id);

				return [
					list.id,
					page.items.filter((field) => field.kind === 'dropdown' && field.archived_at === null)
				] as const;
			})
		),
		Promise.all(
			lists.map(async (list) => {
				const page = await locals.api.api.epics.list(list.id, { limit: 100 });

				return [list.id, page.items.filter((epic) => epic.archived_at === null)] as const;
			})
		),
		// Who the backlog's story points are hidden from (the column stays, its values do not).
		locals.api.api.sprints.backlogLock(space.id).then((body) => body.point_lock)
	]);

	return {
		space,
		lists,
		// A task linked into a second list comes back from both lists' queries: keep it once.
		backlog: [...new Map(tasks.flat().map((task) => [task.id, task])).values()],
		statuses: Object.fromEntries(statuses),
		fields: Object.fromEntries(fields),
		epics: Object.fromEntries(epics),
		pointLock
	};
};
