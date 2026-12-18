import type { PlanningItemResponse, TaskResponse } from '@lavaup/sdk/rest';
import {
	CALCULATION_LABELS,
	NUMBER_CALCULATIONS,
	VALUE_CALCULATIONS,
	type Calculation
} from '#lib/features/sprints/sprint-list.js';
import { formatEuro, formatMinutes } from './planning';

/**
 * The month groups' footer calculations (ClickUp "Calculate"), one choice per column shared by
 * every month: the same options as the sprint and backlog tables.
 */
export type PlanningColumn = 'assignee' | 'status' | 'tracked' | 'estimate' | `field:${string}`;

export { CALCULATION_LABELS };

/** The task's value for a number field, or null. */
export function numberValue(task: TaskResponse, fieldId: string): number | null {
	const value = task.fields.find((entry) => entry.field_id === fieldId)?.value;

	return typeof value === 'number' ? value : null;
}

/** Time and number columns get Sum/Average/Min/Max; assignee and status only count. */
export function calculationsFor(column: PlanningColumn): readonly Calculation[] {
	return column === 'assignee' || column === 'status' ? VALUE_CALCULATIONS : NUMBER_CALCULATIONS;
}

/** Until a column is changed: sums under time and numbers (as before), nothing elsewhere. */
export function defaultCalculation(column: PlanningColumn): Calculation {
	return column === 'assignee' || column === 'status' ? 'none' : 'sum';
}

/** The item's numeric value in the column; null when the cell is empty (no time counts as empty). */
function valueOf(item: PlanningItemResponse, column: PlanningColumn): number | null {
	if (column === 'tracked') return item.tracked_seconds > 0 ? item.tracked_seconds : null;
	if (column === 'estimate') return item.estimate_minutes > 0 ? item.estimate_minutes : null;
	if (column.startsWith('field:')) return numberValue(item.task, column.slice('field:'.length));

	return null;
}

function isFilled(item: PlanningItemResponse, column: PlanningColumn): boolean {
	if (column === 'assignee') return item.task.assignees.length > 0;
	if (column === 'status') return true;

	return valueOf(item, column) !== null;
}

/** The calculation's result as the footer shows it, or null when there is nothing to show. */
export function calculatePlanning(
	items: readonly PlanningItemResponse[],
	column: PlanningColumn,
	kind: Calculation
): string | null {
	if (kind === 'none') return null;
	if (kind === 'filled' || kind === 'empty') {
		const filled = items.filter((item) => isFilled(item, column)).length;

		return String(kind === 'filled' ? filled : items.length - filled);
	}
	const numbers = items.flatMap((item) => valueOf(item, column) ?? []);
	let result: number;

	if (kind === 'sum') result = numbers.reduce((sum, value) => sum + value, 0);
	else if (numbers.length === 0) return null;
	else if (kind === 'average')
		result = numbers.reduce((sum, value) => sum + value, 0) / numbers.length;
	else result = kind === 'min' ? Math.min(...numbers) : Math.max(...numbers);

	if (column === 'tracked') return formatMinutes(result / 60);
	if (column === 'estimate') return formatMinutes(result);

	return formatEuro(Math.round(result * 100) / 100);
}
