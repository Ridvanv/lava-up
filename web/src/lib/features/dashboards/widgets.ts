import type { WidgetKind, WidgetLayout, WidgetResponse } from '@lavaup/sdk/rest';

export type WidgetMeta = {
	readonly kind: WidgetKind;
	readonly label: string;
	readonly description: string;
	readonly width: number;
	readonly height: number;
};

/** The widget catalog, in the order the "Add widget" picker shows it. */
export const WIDGETS: readonly WidgetMeta[] = [
	{
		kind: 'status_breakdown',
		label: 'Status breakdown',
		description: 'Tasks and points per status or stage, with progress.',
		width: 6,
		height: 4
	},
	{
		kind: 'workload',
		label: 'Workload',
		description: 'Open tasks and points per person.',
		width: 6,
		height: 4
	},
	{
		kind: 'sprint_burndown',
		label: 'Sprint burndown',
		description: 'Remaining work day by day in one sprint.',
		width: 6,
		height: 4
	},
	{
		kind: 'time_tracked',
		label: 'Time tracked',
		description: 'Time spent against estimates, per person or epic.',
		width: 6,
		height: 4
	},
	{
		kind: 'task_list',
		label: 'Task list',
		description: 'A live list of tasks from one list, sorted your way.',
		width: 6,
		height: 5
	},
	{
		kind: 'custom_field_summary',
		label: 'Custom field summary',
		description: 'Totals and averages of a number or dropdown field.',
		width: 6,
		height: 3
	},
	{
		kind: 'note',
		label: 'Note',
		description: 'Text for context, goals or links.',
		width: 6,
		height: 2
	}
];

const NOTE: WidgetMeta = {
	kind: 'note',
	label: 'Note',
	description: 'Text for context, goals or links.',
	width: 6,
	height: 2
};

export function metaOf(kind: WidgetKind): WidgetMeta {
	return WIDGETS.find((meta) => meta.kind === kind) ?? NOTE;
}

export const COLUMNS = 12;

/** The first free spot from the top that fits `width` × `height` on the 12-column grid. */
export function nextLayout(
	widgets: readonly Pick<WidgetResponse, 'layout'>[],
	width: number,
	height: number
): WidgetLayout {
	const size = Math.max(1, Math.min(COLUMNS, width));
	const taken = (column: number, row: number) =>
		widgets.some(
			({ layout }) =>
				column < layout.x + layout.width &&
				column + size > layout.x &&
				row < layout.y + layout.height &&
				row + height > layout.y
		);

	for (let row = 0; row < 200; row += 1) {
		for (let column = 0; column + size <= COLUMNS; column += 1) {
			if (!taken(column, row)) return { x: column, y: row, width: size, height };
		}
	}

	return { x: 0, y: 0, width: size, height };
}

/** Puts widgets in reading order (top to bottom, left to right). */
export function readingOrder<T extends Pick<WidgetResponse, 'layout'>>(widgets: readonly T[]): T[] {
	return [...widgets].sort(
		(left, right) => left.layout.y - right.layout.y || left.layout.x - right.layout.x
	);
}

/**
 * Re-flows widgets after one moves one step in reading order or changes width: every widget is
 * placed again, in order, at the first spot that fits.
 */
export function reflow(
	widgets: readonly Pick<WidgetResponse, 'id' | 'layout'>[],
	change?: { id: string; move?: -1 | 1; width?: number }
): { id: string; layout: WidgetLayout }[] {
	const order = readingOrder(widgets);

	if (change?.move !== undefined) {
		const index = order.findIndex((widget) => widget.id === change.id);
		const target = index + change.move;
		const moving = order[index];
		const other = order[target];

		if (moving !== undefined && other !== undefined) {
			order[index] = other;
			order[target] = moving;
		}
	}
	const placed: { id: string; layout: WidgetLayout }[] = [];

	for (const widget of order) {
		const width =
			widget.id === change?.id && change.width !== undefined ? change.width : widget.layout.width;

		placed.push({ id: widget.id, layout: nextLayout(placed, width, widget.layout.height) });
	}

	return placed;
}

export type ScopeKind = 'workspace' | 'group' | 'sprint';

export function scopeConfig(kind: ScopeKind, id: string): { kind: ScopeKind; id: string } {
	return { kind, id };
}

/** `5400` → `1h 30m`. */
export function formatSeconds(seconds: number): string {
	const minutes = Math.round(seconds / 60);
	const hours = Math.floor(minutes / 60);
	const rest = minutes % 60;

	if (hours === 0) return `${rest}m`;

	return rest === 0 ? `${hours}h` : `${hours}h ${rest}m`;
}
