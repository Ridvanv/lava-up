import type { PlainFieldValue, TaskFieldValueResponse } from '@lavaup/sdk/rest';

/** The stored value of one field on a task, or undefined when it has none. */
export function fieldValue(
	values: readonly TaskFieldValueResponse[],
	fieldId: string
): PlainFieldValue | undefined {
	return values.find((entry) => entry.field_id === fieldId)?.value;
}

export const asText = (value: PlainFieldValue | undefined): string =>
	typeof value === 'string' ? value : typeof value === 'number' ? String(value) : '';

export const asList = (value: PlainFieldValue | undefined): string[] =>
	Array.isArray(value) ? value : [];

/** What the user typed into a number field: a finite number, null for empty, or undefined if invalid. */
export function parseNumber(text: string): number | null | undefined {
	const trimmed = text.trim().replace(',', '.');

	if (trimmed === '') return null;
	const number = Number(trimmed);

	return Number.isFinite(number) ? number : undefined;
}
