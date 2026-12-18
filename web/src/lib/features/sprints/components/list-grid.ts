import { HIDEABLE_COLUMNS, type ColumnId } from '../sprint-list';
import type { SprintViewState } from '../sprint-view-state.svelte';

/** Compact enough that the default columns fit a laptop screen next to the sidebar (no sideways scroll). */
const WIDTHS: Readonly<Record<ColumnId, string>> = {
	name: 'minmax(220px,1fr)',
	status: '116px',
	list: '130px',
	group: '130px',
	sprint: '132px',
	epic: '130px',
	assignee: '112px',
	due: '96px',
	priority: '100px',
	points: '76px'
};

export function listColumns(view: SprintViewState): ColumnId[] {
	const all: readonly ColumnId[] = ['name', ...HIDEABLE_COLUMNS, 'group'];

	return all.filter((column) => view.isVisible(column));
}

/** Row grid: drag handle + checkbox, the visible columns, the row menu. */
export function listGrid(columns: readonly ColumnId[]): string {
	return ['44px', ...columns.map((column) => WIDTHS[column]), '40px'].join(' ');
}

/**
 * The narrowest a grid row can get: every column at its minimum, plus `extra` (row padding, borders).
 * Tables use it as their min-width, so they fill the screen and only scroll sideways below it.
 * (`w-max` would size them to their longest task name instead and always overflow.)
 */
export function gridMinWidth(template: string, extra = 0): number {
	const tracks = template.match(/minmax\(\s*(\d+)px|(?<![\w(,])(\d+)px/g) ?? [];

	return tracks.reduce((sum, track) => sum + Number(/\d+/.exec(track)?.[0] ?? 0), extra);
}
