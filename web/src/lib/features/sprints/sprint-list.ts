import { z } from 'zod';
import type { StatusResponse, TaskPriority, TaskResponse } from '@lavaup/sdk/rest';
import { totalPoints } from '#lib/features/tasks/sprint-points.js';

/** Columns of the List view. `name` is always shown. */
export type ColumnId =
	| 'name'
	| 'status'
	| 'list'
	| 'sprint'
	| 'epic'
	| 'assignee'
	| 'due'
	| 'priority'
	| 'points'
	| 'group';

export type HideableColumn = Exclude<ColumnId, 'name' | 'group'>;

export const HIDEABLE_COLUMNS: readonly HideableColumn[] = [
	'status',
	'list',
	'sprint',
	'epic',
	'assignee',
	'due',
	'priority',
	'points'
];
/** `group` shows the grouping field's value as a pill (backlog grouped by a dropdown field). */

export const COLUMN_LABELS: Readonly<Record<ColumnId, string>> = {
	name: 'Name',
	status: 'Status',
	list: 'List',
	group: 'Group',
	sprint: 'Sprints',
	epic: 'Epic',
	assignee: 'Assignee',
	due: 'Due date',
	priority: 'Priority',
	points: 'Sprint points'
};

/**
 * Per-column calculation shown below the column (owner note on per-column-options-description.png).
 * Number columns get the numeric ones; every other column can count filled or empty cells.
 */
/** Menu values arrive as plain strings; parse them with this schema instead of casting. */
export const calculationSchema = z.enum([
	'none',
	'sum',
	'average',
	'min',
	'max',
	'filled',
	'empty'
]);

export type Calculation = z.infer<typeof calculationSchema>;

export const NUMBER_CALCULATIONS: readonly Calculation[] = [
	'none',
	'sum',
	'average',
	'min',
	'max',
	'filled',
	'empty'
];

export const VALUE_CALCULATIONS: readonly Calculation[] = ['none', 'filled', 'empty'];

export const CALCULATION_LABELS: Readonly<Record<Calculation, string>> = {
	none: 'None',
	sum: 'Sum',
	average: 'Average',
	min: 'Min',
	max: 'Max',
	filled: 'Count filled',
	empty: 'Count empty'
};

export type SortDirection = 'asc' | 'desc';

export type ColumnSort = { readonly column: ColumnId; readonly direction: SortDirection };

export type StatusGroup = {
	readonly status: StatusResponse;
	readonly tasks: readonly TaskResponse[];
};

const PRIORITY_RANK: Readonly<Record<TaskPriority, number>> = {
	urgent: 0,
	high: 1,
	normal: 2,
	low: 3
};

type Compare = (left: TaskResponse, right: TaskResponse) => number;

/** Compares two possibly-empty values; empty cells sort last whatever the direction (applied later). */
function by<T>(
	get: (task: TaskResponse) => T | null,
	compare: (left: T, right: T) => number
): Compare {
	return (left, right) => {
		const leftValue = get(left);
		const rightValue = get(right);

		if (leftValue === null || rightValue === null) {
			return leftValue === rightValue ? 0 : leftValue === null ? 1 : -1;
		}

		return compare(leftValue, rightValue);
	};
}

const text = (left: string, right: string) => left.localeCompare(right);
const number = (left: number, right: number) => left - right;

/** One typed comparator per column (no shared "any value" accessor). */
const COMPARATORS: Readonly<Record<ColumnId, Compare>> = {
	name: by((task) => task.title, text),
	status: by((task) => task.status.name, text),
	list: by((task) => task.group_id, text),
	group: () => 0,
	sprint: by((task) => task.sprint_id, text),
	epic: by((task) => task.epic_id, text),
	assignee: by((task) => task.assignees[0]?.display_name ?? null, text),
	due: by((task) => task.due_date, text), // YYYY-MM-DD sorts as text
	priority: by((task) => (task.priority === null ? null : PRIORITY_RANK[task.priority]), number),
	points: by((task) => totalPoints(task), number)
};

/** Whether a cell has a value ("Count filled" / "Count empty"). */
export function isFilled(task: TaskResponse, column: ColumnId): boolean {
	switch (column) {
		case 'name':
		case 'status':
		case 'list':
			return true;
		case 'group':
			return false;
		case 'sprint':
			return task.sprint_id !== null;
		case 'epic':
			return task.epic_id !== null;
		case 'assignee':
			return task.assignees.length > 0;
		case 'due':
			return task.due_date !== null;
		case 'priority':
			return task.priority !== null;
		case 'points':
			return totalPoints(task) !== null;
	}
}

/** Columns the sort menu offers: every column the List view can show, name included. */
export const SORTABLE_COLUMNS: readonly ColumnId[] = ['name', ...HIDEABLE_COLUMNS];

/** The epic filter's "No epic" choice. */
export const NO_EPIC = 'none';

/** Epic filter: with no epics picked every task passes; otherwise its epic (or "No epic") must be picked. */
export function matchesEpics(task: TaskResponse, epicIds: readonly string[]): boolean {
	return epicIds.length === 0 || epicIds.includes(task.epic_id ?? NO_EPIC);
}

/**
 * Assignee filter: with no people picked every task passes; otherwise one of the picked people must
 * be assigned to the task or to one of its subtasks (work on a subtask is work in that task).
 */
export function matchesAssignees(
	task: TaskResponse,
	userIds: readonly string[],
	descendants: readonly TaskResponse[] = []
): boolean {
	const assigned = (item: TaskResponse) =>
		item.assignees.some((person) => userIds.includes(person.user_id));

	return userIds.length === 0 || assigned(task) || descendants.some(assigned);
}

/** Numeric value for Sum/Average/Min/Max; only Sprint points is a number column. */
function numericValue(task: TaskResponse, column: ColumnId): number | null {
	return column === 'points' ? totalPoints(task) : null;
}

/** Sorts a copy; empty cells always go last, ties keep the backend's position order. */
export function sortTasks(tasks: readonly TaskResponse[], sort: ColumnSort | null): TaskResponse[] {
	const byPosition = [...tasks].sort((left, right) => left.position - right.position);

	if (sort === null) return byPosition;
	const compare = COMPARATORS[sort.column];

	return byPosition.sort((left, right) => {
		const result = compare(left, right);
		// Keep empties last in both directions: only flip real comparisons.
		const leftEmpty = !isFilled(left, sort.column);
		const rightEmpty = !isFilled(right, sort.column);

		if (leftEmpty !== rightEmpty) return leftEmpty ? 1 : -1;

		return sort.direction === 'asc' ? result : -result;
	});
}

/** Tasks per status, in the group's status order. Empty statuses are left out unless `includeEmpty`. */
export function groupByStatus(
	statuses: readonly StatusResponse[],
	tasks: readonly TaskResponse[],
	includeEmpty = false
): StatusGroup[] {
	return [...statuses]
		.filter((status) => status.archived_at === null)
		.sort((left, right) => left.position - right.position)
		.map((status) => ({ status, tasks: tasks.filter((task) => task.status.id === status.id) }))
		.filter((group) => includeEmpty || group.tasks.length > 0);
}

/** Result of a column calculation, or null when there is nothing to show. */
export function calculate(
	tasks: readonly TaskResponse[],
	column: ColumnId,
	kind: Calculation
): number | null {
	if (kind === 'none') return null;
	if (kind === 'filled') return tasks.filter((task) => isFilled(task, column)).length;
	if (kind === 'empty') return tasks.filter((task) => !isFilled(task, column)).length;
	const numbers = tasks.flatMap((task) => numericValue(task, column) ?? []);

	if (numbers.length === 0) return kind === 'sum' ? 0 : null;
	const total = numbers.reduce((sum, value) => sum + value, 0);

	if (kind === 'sum') return total;
	if (kind === 'average') return Math.round((total / numbers.length) * 10) / 10;

	return kind === 'min' ? Math.min(...numbers) : Math.max(...numbers);
}

export function sumPoints(tasks: readonly TaskResponse[]): number {
	return tasks.reduce((total, task) => total + (totalPoints(task) ?? 0), 0);
}

/** Red if overdue, amber if due today. Dates are `YYYY-MM-DD`. */
export function dueTone(
	due: string | null,
	today: string,
	completed: boolean
): 'overdue' | 'today' | 'normal' {
	if (due === null || completed) return 'normal';
	if (due < today) return 'overdue';

	return due === today ? 'today' : 'normal';
}

const MONTH_DAY = new Intl.DateTimeFormat('en-US', {
	month: 'short',
	day: 'numeric',
	timeZone: 'UTC'
});

/** "2026-11-20" → "Nov 20" (a calendar date, so formatted in UTC to avoid shifting days). */
export function formatDay(date: string): string {
	return MONTH_DAY.format(new Date(`${date}T00:00:00Z`));
}

/** "Nov 10–23" or "Nov 28–Dec 11". */
export function formatRange(start: string, end: string): string {
	const from = formatDay(start);
	const to = formatDay(end);

	return from.slice(0, 3) === to.slice(0, 3) ? `${from}–${to.slice(4)}` : `${from}–${to}`;
}

/** Local calendar date as `YYYY-MM-DD`. */
export function todayIso(now = new Date()): string {
	const pad = (value: number) => String(value).padStart(2, '0');

	return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}
