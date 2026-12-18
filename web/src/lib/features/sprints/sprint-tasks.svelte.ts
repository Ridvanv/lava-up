import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

/** The sprint's tasks (seeded by the page `load`) and the mutations the List view needs. */
export class SprintTasksState {
	tasks = $state<TaskResponse[]>([]);
	isSaving = $state(false);

	readonly #app: AppProviderClass;
	#groupId: string;
	#sprintId: string;

	constructor(
		app: AppProviderClass,
		groupId: string,
		sprintId: string,
		initial: readonly TaskResponse[]
	) {
		this.#app = app;
		this.#groupId = groupId;
		this.#sprintId = sprintId;
		this.tasks = [...initial];
	}

	hydrate(groupId: string, sprintId: string, tasks: readonly TaskResponse[]): void {
		this.#groupId = groupId;
		this.#sprintId = sprintId;
		this.tasks = [...tasks];
	}

	/** Creates a task in the given status and plans it into this sprint. Rethrows for the form. */
	async create(title: string, statusId: string): Promise<TaskResponse> {
		this.isSaving = true;
		try {
			const created = await this.#app.api.tasks.createGroupsTasks(this.#groupId, {
				title,
				status_id: statusId
			});

			await this.#app.api.sprints.addTasks(this.#sprintId, { task_ids: [created.id] });
			const planned: TaskResponse = { ...created, sprint_id: this.#sprintId };

			this.tasks = [...this.tasks, planned];

			return planned;
		} finally {
			this.isSaving = false;
		}
	}

	/**
	 * Moves a task to another status (Board drag and drop). Optimistic: status is a single-field,
	 * reversible edit; rolls back and rethrows on error.
	 */
	async setStatus(taskId: string, status: StatusResponse): Promise<void> {
		const before = this.tasks.find((task) => task.id === taskId);

		if (before === undefined || before.status.id === status.id) return;
		const moved = {
			id: status.id,
			name: status.name,
			color: status.color,
			category: status.category
		};

		this.#replace({ ...before, status: moved });
		try {
			const saved = await this.#app.api.tasks.update(taskId, { status_id: status.id });

			this.#replace(saved);
		} catch (error) {
			this.#replace(before);
			throw error;
		}
	}

	#replace(next: TaskResponse): void {
		this.tasks = this.tasks.map((task) => (task.id === next.id ? next : task));
	}
}
