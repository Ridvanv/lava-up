import { error } from '@sveltejs/kit';
import { isApiError, paginate } from '@lavaup/sdk';
import type { TaskResponse } from '@lavaup/sdk/rest';
import { locateSprint } from '#lib/features/sprints/space-tree.js';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, params, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();

	try {
		const sprint = await api.sprints.get(params.sprintId);
		// Tasks and their subtasks in one listing: subtask assignees count in the people stack,
		// the assignee filter and profiles, so they are known before any row is expanded.
		const all: TaskResponse[] = [];
		const [statuses] = await Promise.all([
			api.statuses.list(sprint.group_id),
			(async () => {
				const pages = paginate((cursor) =>
					api.tasks.listGroupsTasks(sprint.group_id, {
						sprint_id: sprint.id,
						limit: 100,
						...(cursor === undefined ? {} : { cursor })
					})
				);

				for await (const task of pages) all.push(task);
			})()
		]);

		const tasks = all.filter((task) => task.parent_task_id === null);
		const subtasks = all.reduce<Record<string, TaskResponse[]>>((byParent, task) => {
			if (task.parent_task_id !== null)
				byParent[task.parent_task_id] = [...(byParent[task.parent_task_id] ?? []), task];

			return byParent;
		}, {});

		return {
			sprint,
			statuses: statuses.items,
			tasks,
			subtasks,
			location: locateSprint(spaces, sprint.id)
		};
	} catch (cause) {
		if (isApiError(cause, 'not_found') || isApiError(cause, 'forbidden'))
			error(404, 'Sprint not found');
		throw cause;
	}
};
