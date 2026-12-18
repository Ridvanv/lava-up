import type { TemplateKind } from '@lavaup/sdk/rest';

export const KINDS: readonly TemplateKind[] = [
	'todo_list',
	'task',
	'checklist',
	'status_set',
	'doc'
];

export const KIND_LABEL: Record<TemplateKind, string> = {
	task: 'Task',
	checklist: 'Checklist',
	status_set: 'Statuses',
	doc: 'Doc',
	todo_list: 'To-do list'
};

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** The item texts stored in a to-do template's payload (`{ items: [{ text }] }`). */
export function itemsOf(payload: unknown): string[] {
	if (!isRecord(payload) || !Array.isArray(payload['items'])) return [];

	return payload['items'].flatMap((item: unknown) =>
		isRecord(item) && typeof item['text'] === 'string' && item['text'].trim() !== ''
			? [item['text']]
			: []
	);
}

/** Textarea lines → item texts: trimmed, blanks dropped, at most 200. */
export function parseItems(text: string): string[] {
	return text
		.split('\n')
		.map((line) => line.trim())
		.filter((line) => line !== '')
		.slice(0, 200);
}

/** One editable row in the template builder; `id` keeps focus and keys stable while editing. */
export type DraftItem = { readonly id: string; text: string };

let nextId = 0;

export function draftItem(text = ''): DraftItem {
	nextId += 1;

	return { id: `item-${String(nextId)}`, text };
}

/** A new empty row right after `index` (Enter in the builder). */
export function insertAfter(items: readonly DraftItem[], index: number): DraftItem[] {
	return [...items.slice(0, index + 1), draftItem(), ...items.slice(index + 1)];
}

/** Moves the row at `index` by `delta` (−1 up, +1 down); out of range leaves the list as is. */
export function moveItem(items: readonly DraftItem[], index: number, delta: number): DraftItem[] {
	const target = index + delta;

	if (target < 0 || target >= items.length) return [...items];
	const next = [...items];
	const [moved] = next.splice(index, 1);

	if (moved !== undefined) next.splice(target, 0, moved);

	return next;
}

/** The texts to save: trimmed, blanks dropped, at most 200. */
export function cleanItems(items: readonly DraftItem[]): string[] {
	return items
		.map((item) => item.text.trim())
		.filter((text) => text !== '')
		.slice(0, 200);
}

/** Case-insensitive match on name, description and item texts. */
export function matchesTemplate(
	template: { name: string; description: string | null; payload: unknown },
	query: string
): boolean {
	const needle = query.trim().toLowerCase();

	if (needle === '') return true;

	return [template.name, template.description ?? '', ...itemsOf(template.payload)].some((text) =>
		text.toLowerCase().includes(needle)
	);
}
