import { getContext, setContext } from 'svelte';
import type { TaskResponse, TaskTimeResponse, TimeEntryResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import { TaskActions, type TaskStore } from './task-actions.svelte';

const PAGE_CONTEXT = Symbol('taskPage');

/** What the task page's load returns that this state keeps. */
export interface TaskPageData {
	readonly task: TaskResponse;
	readonly subtasks: readonly TaskResponse[];
	readonly time: TaskTimeResponse;
	readonly timeEntries: readonly TimeEntryResponse[];
}

/**
 * The task page (ClickUp's task view). Field edits on the task and its subtasks go through the same
 * `TaskActions` as the list views (optimistic, rolled back on error); this class adds the time estimate
 * and the signed-in user's timer, which are not task fields.
 */
export class TaskPageState implements TaskStore {
	tasks = $state<TaskResponse[]>([]);
	time = $state<TaskTimeResponse | null>(null);
	entries = $state<TimeEntryResponse[]>([]);
	readonly actions: TaskActions;

	readonly #app: AppProviderClass;
	#seed: TaskResponse;

	constructor(app: AppProviderClass, data: TaskPageData) {
		this.#app = app;
		this.#seed = data.task;
		this.actions = new TaskActions(app, this, null);
		this.sync(data);
	}

	/** The task, as edited (a subtask lives in `actions.subtasks` under its parent). */
	get task(): TaskResponse {
		const id = this.#seed.id;
		const parent = this.#seed.parent_task_id;
		const found =
			parent === null
				? this.tasks.find((item) => item.id === id)
				: this.actions.subtasks[parent]?.find((item) => item.id === id);

		return found ?? this.#seed;
	}

	get subtasks(): TaskResponse[] {
		return this.actions.subtasks[this.#seed.id] ?? [];
	}

	/** Takes the server's copy after a load (navigation or a refresh). */
	sync(data: TaskPageData): void {
		const { task } = data;

		this.#seed = task;
		this.tasks = task.parent_task_id === null ? [task] : [];
		this.actions.subtasks = {
			[task.id]: [...data.subtasks],
			...(task.parent_task_id === null ? {} : { [task.parent_task_id]: [task] })
		};
		this.time = data.time;
		this.entries = [...data.timeEntries];
	}

	/** The signed-in user's running timer on this task, if any. */
	runningEntry(userId: string | undefined): TimeEntryResponse | undefined {
		return this.entries.find((entry) => entry.ended_at === null && entry.user_id === userId);
	}

	async setEstimate(minutes: number | null): Promise<void> {
		const before = this.time;

		if (before !== null) this.time = { ...before, estimate_minutes: minutes };
		try {
			await this.#app.api.time.setEstimate(this.task.id, { minutes });
			this.time = await this.#app.api.time.get(this.task.id);
		} catch (error) {
			this.time = before;
			throw error;
		}
	}

	async startTimer(): Promise<void> {
		const entry = await this.#app.api.time.start(this.task.id, {});

		this.entries = [entry, ...this.entries.filter((item) => item.id !== entry.id)];
	}

	async stopTimer(entry: TimeEntryResponse): Promise<void> {
		const stopped = await this.#app.api.time.stop(entry.id);

		this.entries = this.entries.map((item) => (item.id === stopped.id ? stopped : item));
		this.time = await this.#app.api.time.get(this.task.id);
	}
}

export function setTaskPage(state: TaskPageState): void {
	setContext(PAGE_CONTEXT, state);
}

export function getTaskPage(): TaskPageState {
	const state = getContext<TaskPageState | undefined>(PAGE_CONTEXT);

	if (state === undefined) throw new Error('TaskPageState not found: set it in the task page.');

	return state;
}
