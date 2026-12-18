/** A person who can be mentioned. */
export interface Mentionable {
	readonly user_id: string;
	readonly display_name: string;
}

/**
 * The "@query" being typed right before the caret, if any: `start` is the index of "@".
 * A mention starts the text or follows whitespace, and stops at a line break.
 */
export function mentionQuery(text: string, caret: number): { start: number; query: string } | null {
	const before = text.slice(0, caret);
	const match = /(?:^|\s)@([^\s@<>]{0,30}(?: [^\s@<>]{0,30})?)$/u.exec(before);

	if (match === null) return null;
	const query = match[1] ?? '';

	return { start: caret - query.length - 1, query };
}

/** Puts "@Name " in place of the "@query" at `start`; returns the new text and caret. */
export function insertMention(
	text: string,
	start: number,
	caret: number,
	person: Mentionable
): { text: string; caret: number } {
	const inserted = `@${person.display_name} `;

	return {
		text: text.slice(0, start) + inserted + text.slice(caret),
		caret: start + inserted.length
	};
}

/**
 * Turns "@Name" of the people picked in the box into the backend's `<@user-id>` before sending.
 * Longer names go first, so "@Ana Maria" is not taken for "@Ana".
 */
export function encodeMentions(text: string, people: readonly Mentionable[]): string {
	const ordered = [...people].sort(
		(left, right) => right.display_name.length - left.display_name.length
	);
	let result = text;

	for (const person of ordered)
		result = result.replaceAll(`@${person.display_name}`, `<@${person.user_id}>`);

	return result;
}

/** The reverse of `encodeMentions`, to edit a comment as text: `<@user-id>` → "@Name". */
export function decodeMentions(text: string, people: readonly Mentionable[]): string {
	return people.reduce(
		(result, person) => result.replaceAll(`<@${person.user_id}>`, `@${person.display_name}`),
		text
	);
}
