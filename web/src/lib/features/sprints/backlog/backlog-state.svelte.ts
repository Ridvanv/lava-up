import { paginate } from '@lavaup/sdk';
import type { TaskResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import type { TaskStore } from '#lib/features/tasks/task-actions.svelte.js';

/** A space's backlog: top-level tasks in no sprint. Planning, renaming etc. go through TaskActions. */
export class BacklogState implements TaskStore {
	tasks = $state<TaskResponse[]>([]);
	isSaving = $state(false);
	isLoading = $state(false);

	readonly #app: AppProviderClass;

	constructor(app: AppProviderClass, initial: readonly TaskResponse[]) {
		this.#app = app;
		this.tasks = [...initial];
	}

	/** Loads one list's backlog in the browser (the sprint's Backlog card). */
	async load(listId: string): Promise<void> {
		this.isLoading = true;
		try {
			const items: TaskResponse[] = [];
			const pages = paginate((cursor) =>
				this.#app.api.tasks.listGroupsTasks(listId, {
					backlog: true,
					top_level: true,
					limit: 100,
					...(cursor === undefined ? {} : { cursor })
				})
			);

			for await (const task of pages) items.push(task);
			this.tasks = items;
		} finally {
			this.isLoading = false;
		}
	}

	hydrate(tasks: readonly TaskResponse[]): void {
		this.tasks = [...tasks];
	}

	/** New task straight into a list's backlog (default status, no sprint). Rethrows for the form. */
	async create(listId: string, title: string): Promise<TaskResponse> {
		this.isSaving = true;
		try {
			const created = await this.#app.api.tasks.createGroupsTasks(listId, { title });

			this.tasks = [...this.tasks, created];

			return created;
		} finally {
			this.isSaving = false;
		}
	}
}
