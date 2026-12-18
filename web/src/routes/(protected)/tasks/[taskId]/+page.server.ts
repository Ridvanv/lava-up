import { error } from '@sveltejs/kit';
import { isApiError, paginate } from '@lavaup/sdk';
import type { TaskResponse } from '@lavaup/sdk/rest';
import { resolve } from '$app/paths';
import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
import type { PageServerLoad } from './$types';

async function collect<T>(pages: AsyncGenerator<T, void, undefined>): Promise<T[]> {
	const items: T[] = [];

	for await (const item of pages) items.push(item);

	return items;
}

/** The space and list a task belongs to, for the breadcrumb. */
function locate(spaces: readonly SpaceNode[], task: TaskResponse) {
	for (const space of spaces) {
		const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
		const list =
			lists.find((item) => item.id === task.group_id) ??
			(space.planningGroupId === task.group_id ? { name: 'Planning' } : undefined);

		if (list !== undefined)
			return {
				space: { id: space.id, name: space.name, isTeam: space.isTeam },
				list: { name: list.name }
			};
	}

	return null;
}

export const load: PageServerLoad = async ({ locals, params, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();

	try {
		const task = await api.tasks.get(params.taskId);
		const [
			subtasks,
			statuses,
			links,
			comments,
			activity,
			time,
			timeEntries,
			checklists,
			attachments,
			relations,
			watchers,
			fields,
			epics,
			recurrence,
			lists
		] = await Promise.all([
			collect(
				paginate((cursor) =>
					api.tasks.subtasks(task.id, { limit: 100, ...(cursor === undefined ? {} : { cursor }) })
				)
			),
			api.statuses.list(task.group_id),
			api.github.listTaskLinks(task.id),
			api.comments.list(task.id, { limit: 50 }),
			api.tasks.activity(task.id, { limit: 100 }),
			api.time.get(task.id),
			api.time.listOfTask(task.id, { limit: 100 }),
			api.checklists.list(task.id),
			api.attachments.ofTask(task.id),
			api.tasks.ofTask(task.id),
			api.tasks.listWatchers(task.id),
			api.fields.list(task.group_id),
			api.epics.list(task.group_id, { limit: 100 }),
			api.recurrence.get(task.id),
			api.tasks.listTasksLinks(task.id)
		]);
		const location = locate(spaces, task);

		return {
			task,
			subtasks,
			statuses: statuses.items,
			links,
			comments: comments.items,
			activity: activity.items,
			time,
			timeEntries: timeEntries.items,
			checklists: checklists.items,
			attachments: attachments.items,
			relations: relations.items,
			watchers: watchers.items,
			fields: fields.items.filter((field) => field.archived_at === null),
			epics: epics.items.filter((epic) => epic.archived_at === null),
			recurrence,
			lists,
			location,
			backlogHref:
				location === null
					? null
					: location.space.isTeam
						? resolve('/(protected)/spaces/[spaceId]/planning', { spaceId: location.space.id })
						: resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: location.space.id })
		};
	} catch (cause) {
		if (isApiError(cause, 'not_found') || isApiError(cause, 'forbidden'))
			error(404, 'Task not found');
		throw cause;
	}
};
