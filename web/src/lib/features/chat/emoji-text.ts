/** Pure helpers for Fluent emoji in chat text. Messages store plain Unicode emoji. */

export type EmojiPart =
	| { readonly type: 'text'; readonly text: string }
	| { readonly type: 'emoji'; readonly id: string; readonly glyph: string };

const VARIATION = 0xfe0f;
/** Graphemes that are drawn as emoji by default, or ask to be with U+FE0F. */
const EMOJI_LIKE = /\p{Emoji_Presentation}|\uFE0F|\p{Regional_Indicator}/u;
const segmenter =
	typeof Intl !== 'undefined' && 'Segmenter' in Intl
		? new Intl.Segmenter(undefined, { granularity: 'grapheme' })
		: null;

/** The lookup key for a glyph or a catalog id: code points in hex, without U+FE0F. */
export function emojiKey(glyph: string): string {
	const codes: string[] = [];

	// Code points on purpose: the key spells out every one of them.
	for (const char of glyph) {
		const code = char.codePointAt(0) ?? 0;

		if (code !== VARIATION) codes.push(code.toString(16).padStart(4, '0'));
	}

	return codes.join('-');
}

export function keyOfId(id: string): string {
	return id
		.split('-')
		.filter((code) => code !== 'fe0f')
		.join('-');
}

function graphemes(text: string): string[] {
	if (segmenter === null) return Array.from(text, (char) => char);

	return Array.from(segmenter.segment(text), (part) => part.segment);
}

/** Splits text into plain runs and emoji the catalog knows (`ids`: key → catalog id). */
export function splitEmoji(text: string, ids: ReadonlyMap<string, string>): EmojiPart[] {
	if (ids.size === 0 || !EMOJI_LIKE.test(text)) return [{ type: 'text', text }];
	const out: EmojiPart[] = [];
	let run = '';

	for (const grapheme of graphemes(text)) {
		const id = EMOJI_LIKE.test(grapheme) ? ids.get(emojiKey(grapheme)) : undefined;

		if (id === undefined) {
			run += grapheme;
			continue;
		}
		if (run !== '') out.push({ type: 'text', text: run });
		run = '';
		out.push({ type: 'emoji', id, glyph: grapheme });
	}
	if (run !== '') out.push({ type: 'text', text: run });

	return out;
}

/** A message of one to three emoji and nothing else is drawn large. */
export function isJumbo(parts: readonly EmojiPart[]): boolean {
	let count = 0;

	for (const part of parts) {
		if (part.type === 'emoji') count += 1;
		else if (part.text.trim() !== '') return false;
	}

	return count > 0 && count <= 3;
}

/** The `:query` being typed right before the caret (two characters or more), if any. */
export function activeShortcode(
	text: string,
	caret: number
): { start: number; query: string } | null {
	const before = text.slice(0, caret);
	const match = /(^|\s):([a-z0-9_+-]{2,30})$/i.exec(before);

	if (match === null) return null;
	const query = match[2] ?? '';

	return { start: caret - query.length - 1, query: query.toLowerCase() };
}

/** Replaces `[start, end)` with the glyph; returns the text and the caret after it. */
export function insertAt(
	text: string,
	start: number,
	end: number,
	glyph: string
): { text: string; caret: number } {
	return { text: text.slice(0, start) + glyph + text.slice(end), caret: start + glyph.length };
}

export type Searchable = {
	readonly name: string;
	readonly shortcode: string;
	readonly keywords: readonly string[];
};

/** Shortcode prefix first, then name words, then keywords. */
export function searchEmoji<T extends Searchable>(
	emojis: readonly T[],
	query: string,
	limit: number
): T[] {
	const needle = query.trim().toLowerCase().replace(/\s+/g, '_');

	if (needle === '') return emojis.slice(0, limit);
	const words = needle.replace(/_/g, ' ');
	const scored: { emoji: T; score: number; index: number }[] = [];

	emojis.forEach((emoji, index) => {
		const name = emoji.name.toLowerCase();
		const score = emoji.shortcode.startsWith(needle)
			? 0
			: name.split(/\s+/).some((word) => word.startsWith(words))
				? 1
				: emoji.shortcode.includes(needle)
					? 2
					: emoji.keywords.some((keyword) => keyword.startsWith(words))
						? 3
						: -1;

		if (score >= 0) scored.push({ emoji, score, index });
	});

	return scored
		.sort((left, right) => left.score - right.score || left.index - right.index)
		.slice(0, limit)
		.map((entry) => entry.emoji);
}
