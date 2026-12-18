import type { FieldKind, StatusCategory } from '@lavaup/sdk/rest';

export const CATEGORY_LABEL: Readonly<Record<StatusCategory, string>> = {
	not_started: 'Not started',
	active: 'Active',
	completed: 'Done',
	cancelled: 'Closed'
};

/** ClickUp groups statuses by stage; the board and lists read them in this order. */
export const CATEGORY_ORDER: readonly StatusCategory[] = [
	'not_started',
	'active',
	'completed',
	'cancelled'
];

export const FIELD_KIND_LABEL: Readonly<Record<FieldKind, string>> = {
	text: 'Text',
	number: 'Number',
	date: 'Date',
	checkbox: 'Checkbox',
	url: 'Website',
	email: 'Email',
	dropdown: 'Dropdown',
	labels: 'Labels',
	user: 'People'
};

/** Kinds whose values are picked from a list of options. */
export function hasOptions(kind: FieldKind): boolean {
	return kind === 'dropdown' || kind === 'labels';
}

/** `ids` with the item at `from` moved one step `by` (-1 up, 1 down); unchanged at the edges. */
export function moveId(ids: readonly string[], id: string, by: -1 | 1): string[] {
	const from = ids.indexOf(id);
	const to = from + by;

	if (from < 0 || to < 0 || to >= ids.length) return [...ids];
	const next = [...ids];
	const [item] = next.splice(from, 1);

	if (item !== undefined) next.splice(to, 0, item);

	return next;
}

/** A name problem shown under the input, or null. Status and field names are unique per list. */
export function nameProblem(name: string, taken: readonly string[], max = 50): string | null {
	const trimmed = name.trim();

	if (trimmed === '') return 'Give it a name.';
	if (trimmed.length > max) return `At most ${String(max)} characters.`;
	if (taken.some((other) => other.toLowerCase() === trimmed.toLowerCase()))
		return 'That name is already used here.';

	return null;
}
