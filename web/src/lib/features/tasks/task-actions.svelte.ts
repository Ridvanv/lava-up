import { getContext, setContext } from 'svelte';
import type {
	EpicResponse,
	StatusResponse,
	TagLabelResponse,
	TagResponse,
	TaskPriority,
	TaskResponse,
	GroupMemberResponse
} from '@lavaup/sdk/rest';
import { paginate } from '@lavaup/sdk';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import type { SprintPointSelection } from './sprint-points.js';
import { noteFor } from './work-note-prompt.svelte.js';

/** Anything that holds a reactive list of tasks (a sprint's tasks, a space's backlog). */
export interface TaskStore {
	tasks: TaskResponse[];
}

const ACTIONS_CONTEXT = Symbol('taskActions');

/**
 * Row-level task mutations shared by the sprint List view and the backlog (hover actions, row menu,
 * drag and drop). Single-field reversible edits are optimistic and roll back on error (13.5);
 * every method rethrows so the caller can toast.
 */
export class TaskActions {
	/** Workspace tags, loaded on first use per workspace. */
	tags = $state<Record<string, TagResponse[]>>({});
	/** Members per list (group id), for assignee pickers; loaded on first use. */
	members = $state<Record<string, GroupMemberResponse[]>>({});
	/** Open epics per list (group id), for the Epic column; loaded on first use. */
	epics = $state<Record<string, EpicResponse[]>>({});
	/** Subtasks per parent task id, loaded the first time the parent is expanded. */
	subtasks = $state<Record<string, TaskResponse[]>>({});
	/** Parent tasks whose subtasks are shown under them. */
	expanded = $state<string[]>([]);
	/** The task whose inline "new subtask" row is open (its row's + button). */
	addingSubtaskTo = $state<string | null>(null);

	readonly #app: AppProviderClass;
	readonly #store: TaskStore;
	/** In-flight or finished epic loads per list (not state: only shares the request). */
	readonly #epicLoads: Record<string, Promise<void> | undefined> = {};
	/** The sprint this view shows, or null for a backlog: decides which tasks leave the view. */
	scopeSprintId: string | null;
	/** Runs after an edit was saved (the task page reloads its activity). */
	onSaved: (() => void) | null = null;

	constructor(app: AppProviderClass, store: TaskStore, scopeSprintId: string | null) {
		this.#app = app;
		this.#store = store;
		this.scopeSprintId = scopeSprintId;
	}

	/** Subtasks the page loaded with its tasks (a sprint loads them all), so rows open instantly. */
	seedSubtasks(byParent: Readonly<Record<string, TaskResponse[]>>): void {
		this.subtasks = { ...byParent };
	}

	/** Every loaded subtask of `taskId`, at any depth. */
	descendantsOf(taskId: string): TaskResponse[] {
		return (this.subtasks[taskId] ?? []).flatMap((child) => [
			child,
			...this.descendantsOf(child.id)
		]);
	}

	isExpanded(taskId: string): boolean {
		return this.expanded.includes(taskId);
	}

	/** The toolbar's subtasks button: shows every parent's subtasks under it, or hides them all. */
	async setAllSubtasks(parents: readonly TaskResponse[], shown: boolean): Promise<void> {
		if (!shown) {
			this.expanded = [];

			return;
		}

		const hidden = parents.filter(
			(parent) => parent.subtask_count > 0 && !this.isExpanded(parent.id)
		);

		await Promise.all(hidden.map((parent) => this.toggleSubtasks(parent)));
	}

	/** Shows or hides a task's subtasks under its row (ClickUp); loads them the first time. */
	async toggleSubtasks(task: TaskResponse): Promise<void> {
		if (this.isExpanded(task.id)) {
			this.expanded = this.expanded.filter((id) => id !== task.id);

			return;
		}

		this.expanded = [...this.expanded, task.id];
		if (this.subtasks[task.id] !== undefined) return;

		try {
			const items: TaskResponse[] = [];
			const pages = paginate((cursor) =>
				this.#app.api.tasks.listGroupsTasks(task.group_id, {
					parent_task_id: task.id,
					limit: 100,
					...(cursor === undefined ? {} : { cursor })
				})
			);

			for await (const subtask of pages) items.push(subtask);
			this.subtasks = { ...this.subtasks, [task.id]: items };
		} catch (error) {
			this.expanded = this.expanded.filter((id) => id !== task.id);

			throw error;
		}
	}

	/** The row's +: shows the task's subtasks and opens a "new subtask" row under them. */
	async startSubtask(task: TaskResponse): Promise<void> {
		if (!this.isExpanded(task.id)) await this.toggleSubtasks(task);
		this.addingSubtaskTo = task.id;
	}

	/** Creates a subtask under `parent`, shows it at the end of its subtasks and counts it on the parent. */
	async createSubtask(parent: TaskResponse, title: string): Promise<TaskResponse> {
		const created = await this.#app.api.tasks.createGroupsTasks(parent.group_id, {
			title,
			parent_task_id: parent.id
		});
		const current = this.#find(parent.id) ?? parent;

		this.subtasks = {
			...this.subtasks,
			[parent.id]: [...(this.subtasks[parent.id] ?? []), created]
		};
		this.#replace({ ...current, subtask_count: current.subtask_count + 1 });
		if (!this.isExpanded(parent.id)) this.expanded = [...this.expanded, parent.id];
		this.onSaved?.();

		return created;
	}

	async loadTags(workspaceId: string): Promise<void> {
		if (this.tags[workspaceId] !== undefined) return;
		const page = await this.#app.api.tags.list(workspaceId);

		this.tags = {
			...this.tags,
			[workspaceId]: [...page.items].sort((left, right) => left.name.localeCompare(right.name))
		};
	}

	/**
	 * A list's (group's) members: only they can be assigned to its tasks (the backend answers 409 for
	 * anyone else), so pickers offer these, not the whole workspace. `fresh` reloads after the people changed.
	 */
	async loadMembers(groupId: string, fresh = false): Promise<void> {
		if (!fresh && this.members[groupId] !== undefined) return;

		const page = await this.#app.api.groups.listGroupsMembers(groupId, { limit: 100 });
		const active = page.items.filter((member) => member.status === 'active');

		this.members = {
			...this.members,
			[groupId]: active.sort((left, right) => left.display_name.localeCompare(right.display_name))
		};
	}

	/** Every row of a list asks at once, so one request per list is shared. */
	loadEpics(groupId: string): Promise<void> {
		const pending = this.#epicLoads[groupId];

		if (pending !== undefined) return pending;
		const load = this.#app.api.epics.list(groupId, { limit: 100 }).then(
			(page) => {
				const open = page.items.filter((epic) => epic.archived_at === null);

				this.epics = { ...this.epics, [groupId]: open };
			},
			(error: unknown) => {
				this.#epicLoads[groupId] = undefined;
				throw error;
			}
		);

		this.#epicLoads[groupId] = load;

		return load;
	}

	/** A top-level task's epic (subtasks follow their parent); null removes it. */
	async setEpic(task: TaskResponse, epicId: string | null): Promise<void> {
		if (task.epic_id === epicId) return;
		await this.#optimistic(task, { ...task, epic_id: epicId }, () =>
			this.#app.api.tasks.setEpic(task.id, { epic_id: epicId })
		);
	}

	async setPriority(task: TaskResponse, priority: TaskPriority | null): Promise<void> {
		if (task.priority === priority) return;
		await this.#optimistic(task, { ...task, priority }, () =>
			this.#app.api.tasks.update(task.id, { priority })
		);
	}

	/** `YYYY-MM-DD` or null to clear. */
	async setDueDate(task: TaskResponse, dueDate: string | null): Promise<void> {
		if (task.due_date === dueDate) return;
		await this.#optimistic(task, { ...task, due_date: dueDate }, () =>
			this.#app.api.tasks.update(task.id, { due_date: dueDate })
		);
	}

	/** `YYYY-MM-DD` or null to clear. */
	async setStartDate(task: TaskResponse, startDate: string | null): Promise<void> {
		if (task.start_date === startDate) return;
		await this.#optimistic(task, { ...task, start_date: startDate }, () =>
			this.#app.api.tasks.update(task.id, { start_date: startDate })
		);
	}

	/** Sets the task's own estimate; its parents' rolled-up points follow at once (ClickUp). */
	async setPoints(task: TaskResponse, points: SprintPointSelection): Promise<void> {
		if (task.story_points === points) return;
		const delta = (points ?? 0) - (task.story_points ?? 0);

		this.#shiftSubtaskPoints(task.parent_task_id, delta);
		try {
			await this.#optimistic(task, { ...task, story_points: points }, () =>
				this.#app.api.tasks.update(task.id, { story_points: points })
			);
		} catch (error) {
			this.#shiftSubtaskPoints(task.parent_task_id, -delta);
			throw error;
		}
	}

	/** Adds or removes one assignee. */
	async setAssignee(
		stale: TaskResponse,
		member: { user_id: string; display_name: string },
		assigned: boolean
	): Promise<void> {
		const task = this.#find(stale.id) ?? stale;
		const has = task.assignees.some((person) => person.user_id === member.user_id);

		if (has === assigned) return;
		const assignees = assigned
			? [...task.assignees, { user_id: member.user_id, display_name: member.display_name }]
			: task.assignees.filter((person) => person.user_id !== member.user_id);

		await this.#optimistic(task, { ...task, assignees }, () =>
			assigned
				? this.#app.api.tasks.addAssignee(task.id, member.user_id)
				: this.#app.api.tasks.removeAssignee(task.id, member.user_id)
		);
	}

	/** Permanent delete (`DELETE /tasks/{id}`, needs `tasks.delete`); callers confirm first. */
	async remove(task: TaskResponse): Promise<void> {
		await this.#app.api.tasks.deleteTasks(task.id);
		this.#drop(task);
	}

	async rename(task: TaskResponse, title: string): Promise<void> {
		const next = title.trim();

		if (next === '' || next === task.title) return;
		await this.#optimistic(task, { ...task, title: next }, () =>
			this.#app.api.tasks.update(task.id, { title: next })
		);
	}

	async toggleTag(stale: TaskResponse, tag: TagLabelResponse): Promise<void> {
		const task = this.#find(stale.id) ?? stale; // build on the latest copy (quick repeated picks)
		const has = task.tags.some((item) => item.id === tag.id);
		const tags = has ? task.tags.filter((item) => item.id !== tag.id) : [...task.tags, tag];

		await this.#optimistic(task, { ...task, tags }, () =>
			has
				? this.#app.api.tasks.removeTag(task.id, tag.id)
				: this.#app.api.tasks.addTag(task.id, tag.id)
		);
	}

	/** Creates a workspace tag and applies it to the task. */
	async createTag(task: TaskResponse, name: string): Promise<void> {
		const tag = await this.#app.api.tags.create(task.workspace_id, { name: name.trim() });
		const known = this.tags[task.workspace_id] ?? [];

		this.tags = {
			...this.tags,
			[task.workspace_id]: [...known, tag].sort((left, right) =>
				left.name.localeCompare(right.name)
			)
		};
		await this.toggleTag(task, { id: tag.id, name: tag.name, color: tag.color });
	}

	async setStatus(task: TaskResponse, status: StatusResponse): Promise<void> {
		if (task.status.id === status.id) return;
		const note = await noteFor(task, status);

		if (note === null) return;
		const moved = {
			id: status.id,
			name: status.name,
			color: status.color,
			category: status.category
		};

		await this.#optimistic(task, { ...task, status: moved }, () =>
			this.#app.api.tasks.update(task.id, {
				status_id: status.id,
				...(note === undefined ? {} : { work_note: note })
			})
		);
	}

	/**
	 * Drag and drop inside a list: optional status change, then `PUT /tasks/{id}/position` after `afterId`
	 * (null = first). `position` is set locally between the neighbours so the row lands at once.
	 */
	async move(
		task: TaskResponse,
		afterId: string | null,
		beforeId: string | null,
		status: StatusResponse | null
	): Promise<void> {
		const before = this.#find(task.id);

		if (before === undefined) return;
		const changes = status !== null && status.id !== before.status.id;
		const note = changes ? await noteFor(before, status) : undefined;

		if (note === null) return;
		const after = afterId === null ? undefined : this.#find(afterId);
		const next = beforeId === null ? undefined : this.#find(beforeId);
		const position =
			((after?.position ?? (next?.position ?? 0) - 2048) +
				(next?.position ?? (after?.position ?? 0) + 2048)) /
			2;
		const moved =
			status === null
				? before.status
				: { id: status.id, name: status.name, color: status.color, category: status.category };

		this.#replace({ ...before, position, status: moved });
		try {
			if (changes)
				await this.#app.api.tasks.update(task.id, {
					status_id: status.id,
					...(note === undefined ? {} : { work_note: note })
				});
			this.#replace(await this.#app.api.tasks.moveTask(task.id, { after_id: afterId }));
		} catch (error) {
			this.#replace(before);
			throw error;
		}
	}

	/** Archive (reversible) removes the task from this view. */
	async archive(task: TaskResponse): Promise<void> {
		await this.#app.api.tasks.archive(task.id);
		this.#drop(task);
	}

	/**
	 * "Add to sprint" / "Move to sprint" (ClickUp): `POST /sprints/{id}/tasks`. Tasks that no longer
	 * belong to this view (the backlog, or another sprint) leave it.
	 */
	async planInto(sprintId: string, ids: readonly string[]): Promise<void> {
		if (ids.length === 0) return;
		await this.#app.api.sprints.addTasks(sprintId, { task_ids: [...ids] });
		const stays = this.scopeSprintId === sprintId;

		this.#store.tasks = stays
			? this.#store.tasks.map((task) =>
					ids.includes(task.id) ? { ...task, sprint_id: sprintId } : task
				)
			: this.#store.tasks.filter((task) => !ids.includes(task.id));
	}

	/** "Remove from sprint": back to the list's backlog (`POST /groups/{id}/backlog`). */
	async returnToBacklog(tasks: readonly TaskResponse[]): Promise<void> {
		const byList = Map.groupBy(tasks, (task) => task.group_id);

		await Promise.all(
			[...byList].map(([groupId, items]) =>
				this.#app.api.sprints.returnToBacklog(groupId, { task_ids: items.map((task) => task.id) })
			)
		);
		const ids = tasks.map((task) => task.id);

		this.#store.tasks =
			this.scopeSprintId === null
				? this.#store.tasks.map((task) =>
						ids.includes(task.id) ? { ...task, sprint_id: null } : task
					)
				: this.#store.tasks.filter((task) => !ids.includes(task.id));
	}

	async #optimistic(
		task: TaskResponse,
		guess: TaskResponse,
		save: () => Promise<TaskResponse>
	): Promise<void> {
		const before = this.#find(task.id) ?? task;

		this.#replace(guess);
		try {
			this.#replace(await save());
			this.onSaved?.();
		} catch (error) {
			this.#replace(before);
			throw error;
		}
	}

	/** A task of the view, or a loaded subtask of one. */
	#find(id: string): TaskResponse | undefined {
		return (
			this.#store.tasks.find((task) => task.id === id) ??
			Object.values(this.subtasks)
				.flat()
				.find((task) => task.id === id)
		);
	}

	/** Takes a deleted or archived task out of the view (and its parent's subtask count). */
	#drop(gone: TaskResponse): void {
		const parentId = gone.parent_task_id;

		if (parentId === null) {
			this.#store.tasks = this.#store.tasks.filter((task) => task.id !== gone.id);

			return;
		}

		const siblings = this.subtasks[parentId] ?? [];

		this.subtasks = {
			...this.subtasks,
			[parentId]: siblings.filter((task) => task.id !== gone.id)
		};
		this.#store.tasks = this.#store.tasks.map((task) =>
			task.id === parentId ? { ...task, subtask_count: Math.max(0, task.subtask_count - 1) } : task
		);
	}

	/** Adds `delta` to the rolled-up subtask points of a task and every ancestor shown in the view. */
	#shiftSubtaskPoints(parentId: string | null, delta: number): void {
		let id = parentId;

		while (id !== null && delta !== 0) {
			const parent = this.#find(id);

			if (parent === undefined) return;
			this.#replace({ ...parent, subtask_points: parent.subtask_points + delta });
			id = parent.parent_task_id;
		}
	}

	#replace(next: TaskResponse): void {
		const swap = (task: TaskResponse) => (task.id === next.id ? next : task);

		if (next.parent_task_id === null) {
			this.#store.tasks = this.#store.tasks.map(swap);

			return;
		}

		const siblings = this.subtasks[next.parent_task_id];

		if (siblings !== undefined)
			this.subtasks = { ...this.subtasks, [next.parent_task_id]: siblings.map(swap) };
	}
}

export function setTaskActions(actions: TaskActions): void {
	setContext(ACTIONS_CONTEXT, actions);
}

export function getTaskActions(): TaskActions {
	const actions = getContext<TaskActions | undefined>(ACTIONS_CONTEXT);

	if (actions === undefined)
		throw new Error('TaskActions not found: set them in the page or layout.');

	return actions;
}
