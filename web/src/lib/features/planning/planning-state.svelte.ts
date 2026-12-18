import type {
	FieldResponse,
	PlanningItemResponse,
	PlanningMemberResponse,
	PlanningResponse,
	StatusResponse,
	TaskResponse
} from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import type { TaskStore } from '#lib/features/tasks/task-actions.svelte.js';
import type { Calculation } from '#lib/features/sprints/sprint-list.js';
import { defaultCalculation, type PlanningColumn } from './planning-calc';

/**
 * The planning page's data: the planning list's top-level tasks with their month, estimate and
 * logged time, the members' capacity, the list's statuses and number fields (e.g. sale price).
 * Implements `TaskStore`, so the shared status and assignee cells edit these rows in place.
 */
export class PlanningState implements TaskStore {
	items = $state<PlanningItemResponse[]>([]);
	members = $state<PlanningMemberResponse[]>([]);
	statuses = $state<StatusResponse[]>([]);
	fields = $state<FieldResponse[]>([]);
	/** The month whose inline "add task" row is open. `''` is the "No month" group. */
	addingIn = $state<string | null>(null);
	collapsed = $state<string[]>([]);
	/** Footer calculation per column, shared by every month (unset columns use the default). */
	calculations = $state<Partial<Record<PlanningColumn, Calculation>>>({});
	isSaving = $state(false);
	/** The prep work the Plan dialog is open for. */
	toPlan = $state<PlanningItemResponse | null>(null);

	readonly workspaceId: string;
	groupId: string;
	readonly #app: AppProviderClass;

	constructor(
		app: AppProviderClass,
		planning: PlanningResponse,
		statuses: StatusResponse[],
		fields: FieldResponse[]
	) {
		this.#app = app;
		this.workspaceId = planning.workspace_id;
		this.groupId = planning.group_id;
		this.hydrate(planning, statuses, fields);
	}

	hydrate(planning: PlanningResponse, statuses: StatusResponse[], fields: FieldResponse[]): void {
		this.groupId = planning.group_id;
		this.items = planning.items;
		this.members = planning.members;
		this.statuses = statuses;
		this.fields = fields;
	}

	/** Number fields shown as columns with a sum (ClickUp "Verkoop Prijs"). */
	get numberFields(): FieldResponse[] {
		return this.fields.filter((field) => field.kind === 'number' && field.archived_at === null);
	}

	get tasks(): TaskResponse[] {
		return this.items.map((item) => item.task);
	}

	set tasks(next: TaskResponse[]) {
		const byId: Record<string, TaskResponse | undefined> = Object.fromEntries(
			next.map((task) => [task.id, task])
		);

		this.items = this.items.flatMap((item) => {
			const task = byId[item.task.id];

			return task === undefined ? [] : [{ ...item, task }];
		});
	}

	calculation(column: PlanningColumn): Calculation {
		return this.calculations[column] ?? defaultCalculation(column);
	}

	setCalculation(column: PlanningColumn, kind: Calculation): void {
		this.calculations = { ...this.calculations, [column]: kind };
	}

	isCollapsed(key: string): boolean {
		return this.collapsed.includes(key);
	}

	toggleCollapsed(key: string): void {
		this.collapsed = this.isCollapsed(key)
			? this.collapsed.filter((other) => other !== key)
			: [...this.collapsed, key];
	}

	#patch(id: string, change: Partial<PlanningItemResponse>): PlanningItemResponse | undefined {
		const before = this.items.find((item) => item.task.id === id);

		if (before !== undefined)
			this.items = this.items.map((item) => (item.task.id === id ? { ...item, ...change } : item));

		return before;
	}

	/** Creates a task in the planning list, planned in `month` (null: no month). */
	async create(title: string, month: string | null): Promise<void> {
		this.isSaving = true;
		try {
			const task = await this.#app.api.tasks.createGroupsTasks(this.groupId, { title });

			if (month !== null)
				await this.#app.api.time.setPlannedMonth(task.id, { planned_month: month });
			this.items = [
				...this.items,
				{ task, planned_month: month, estimate_minutes: 0, tracked_seconds: 0, sprint: null }
			];
		} finally {
			this.isSaving = false;
		}
	}

	/** Moves a task to another month (optimistic). */
	async setMonth(id: string, month: string | null): Promise<void> {
		const before = this.#patch(id, { planned_month: month });

		try {
			await this.#app.api.time.setPlannedMonth(id, { planned_month: month });
		} catch (error) {
			if (before !== undefined) this.#patch(id, before);
			throw error;
		}
	}

	/**
	 * Sets the task's own estimate. The column shows the rolled-up estimate (task + subtasks), so
	 * the difference to the old own estimate is applied to it.
	 */
	async setEstimate(id: string, minutes: number | null, ownBefore: number): Promise<void> {
		const item = this.items.find((candidate) => candidate.task.id === id);

		if (item === undefined) return;
		const total = Math.max(0, item.estimate_minutes - ownBefore + (minutes ?? 0));
		const before = this.#patch(id, { estimate_minutes: total });

		try {
			await this.#app.api.time.setEstimate(id, { minutes });
		} catch (error) {
			if (before !== undefined) this.#patch(id, before);
			throw error;
		}
	}

	/** The task's own estimate in minutes (0 when it has none). */
	async ownEstimate(id: string): Promise<number> {
		const summary = await this.#app.api.time.get(id);

		return summary.estimate_minutes ?? 0;
	}

	/** Sets or clears a number field (sale price) on a task (optimistic). */
	async setNumber(task: TaskResponse, fieldId: string, value: number | null): Promise<void> {
		const others = task.fields.filter((entry) => entry.field_id !== fieldId);
		const next: TaskResponse = {
			...task,
			fields: value === null ? others : [...others, { field_id: fieldId, kind: 'number', value }]
		};
		const before = this.#patch(task.id, { task: next });

		try {
			if (value === null) await this.#app.api.fields.clear(task.id, fieldId);
			else await this.#app.api.fields.set(task.id, fieldId, { value });
		} catch (error) {
			if (before !== undefined) this.#patch(task.id, before);
			throw error;
		}
	}

	/** Sets a member's weekly capacity in minutes (optimistic). */
	async setCapacity(userId: string, minutes: number): Promise<void> {
		const before = this.members;

		this.members = this.members.map((member) =>
			member.user_id === userId ? { ...member, weekly_capacity_minutes: minutes } : member
		);
		try {
			await this.#app.api.workspaces.setCapacity(this.workspaceId, userId, {
				weekly_capacity_minutes: minutes
			});
		} catch (error) {
			this.members = before;
			throw error;
		}
	}
}

export { numberValue } from './planning-calc';
