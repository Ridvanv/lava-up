/** A piece of plain text: words, or a person mentioned as `<@user-id>`. */
export type MentionPart =
	| { readonly kind: 'text'; readonly text: string }
	| { readonly kind: 'mention'; readonly userId: string; readonly name: string };

const MENTION = /<@([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})>/gi;

/** Splits plain text (a notification body) into text and named mentions. */
export function mentionParts(
	text: string,
	nameOf: (userId: string) => string | null
): MentionPart[] {
	const parts: MentionPart[] = [];
	let last = 0;

	for (const match of text.matchAll(MENTION)) {
		const userId = match[1] ?? '';

		if (match.index > last) parts.push({ kind: 'text', text: text.slice(last, match.index) });
		parts.push({ kind: 'mention', userId, name: nameOf(userId) ?? 'Someone' });
		last = match.index + match[0].length;
	}
	if (last < text.length) parts.push({ kind: 'text', text: text.slice(last) });

	return parts;
}
