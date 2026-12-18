import { paginate } from '@lavaup/sdk';
import type {
	TaskResponse,
	TemplateResponse,
	TodoItemResponse,
	TodoListResponse
} from '@lavaup/sdk/rest';
import { addDays, weekStart } from '#lib/features/my-work/my-work.js';
import { todayIso } from '#lib/features/sprints/sprint-list.js';
import type { PageServerLoad } from './$types';

/** My Work: my open tasks, this week's tracked time and the to-do lists of my spaces. */
export const load: PageServerLoad = async ({ locals, parent, depends }) => {
	depends('my-work');
	const api = locals.api.api;
	const { spaces } = await parent();
	const today = todayIso();
	const from = weekStart(today);
	const to = addDays(from, 6);
	const tasks: TaskResponse[] = [];
	const collectTasks = async () => {
		const pages = paginate((cursor) =>
			api.tasks.mine({ archived: false, limit: 100, ...(cursor === undefined ? {} : { cursor }) })
		);

		for await (const task of pages) {
			tasks.push(task);
			if (tasks.length >= 300) break;
		}
	};
	const todoLists = async (): Promise<
		{ spaceId: string; spaceName: string; list: TodoListResponse; items: TodoItemResponse[] }[]
	> => {
		const perSpace = await Promise.all(
			spaces.map(async (space) => {
				const lists = await api.todoLists.list(space.id).catch(() => []);

				return Promise.all(
					lists
						.filter((list) => list.archived_at === null)
						.map(async (list) => ({
							spaceId: space.id,
							spaceName: space.name,
							list,
							items: await api.todoLists.listItems(list.id).catch(() => [])
						}))
				);
			})
		);

		return perSpace.flat();
	};
	const templates = async (): Promise<TemplateResponse[]> =>
		(
			await Promise.all(
				spaces.map((space) => api.templates.list(space.id, { kind: 'todo_list' }).catch(() => []))
			)
		)
			.flat()
			.filter((template) => template.archived_at === null);
	const [, totals, entries, todos, todoTemplates] = await Promise.all([
		collectTasks(),
		api.time.totals({ from, to }).catch(() => null),
		api.time.entries({ from, to, limit: 20 }).catch(() => null),
		todoLists(),
		templates()
	]);

	return {
		today,
		weekFrom: from,
		tasks,
		totals,
		entries: entries?.items ?? [],
		todos,
		todoTemplates
	};
};
