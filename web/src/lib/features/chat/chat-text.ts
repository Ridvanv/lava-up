import type { Mention, MentionKind, MentionResultResponse } from '@lavaup/sdk/rest';

export type Segment =
	| { readonly type: 'text'; readonly text: string }
	| { readonly type: 'mention'; readonly mention: Mention }
	| { readonly type: 'url'; readonly url: string };

const URL_PATTERN = /https?:\/\/[^\s<>()]+[^\s<>().,;:!?'"]/g;

/** The token a mention leaves in the message text. */
export function mentionToken(mention: Pick<Mention, 'kind' | 'label'>): string {
	return mention.kind === 'link' || mention.kind === 'github' ? mention.label : `@${mention.label}`;
}

/**
 * Splits a message into text, mention chips and bare links. A mention matches where its token
 * appears; anything else that looks like a URL becomes a link.
 */
export function segments(body: string, mentions: readonly Mention[]): Segment[] {
	const marks: { start: number; end: number; segment: Segment }[] = [];
	const taken = (start: number, end: number) =>
		marks.some((mark) => start < mark.end && end > mark.start);

	for (const mention of [...mentions].sort(
		(left, right) => right.label.length - left.label.length
	)) {
		const token = mentionToken(mention);
		let from = 0;

		while (token !== '' && from <= body.length) {
			const start = body.indexOf(token, from);

			if (start === -1) break;
			const end = start + token.length;

			if (!taken(start, end)) marks.push({ start, end, segment: { type: 'mention', mention } });
			from = end;
		}
	}
	for (const match of body.matchAll(URL_PATTERN)) {
		const start = match.index;
		const end = start + match[0].length;

		if (!taken(start, end)) marks.push({ start, end, segment: { type: 'url', url: match[0] } });
	}
	marks.sort((left, right) => left.start - right.start);
	const out: Segment[] = [];
	let cursor = 0;

	for (const mark of marks) {
		if (mark.start > cursor) out.push({ type: 'text', text: body.slice(cursor, mark.start) });
		out.push(mark.segment);
		cursor = mark.end;
	}
	if (cursor < body.length) out.push({ type: 'text', text: body.slice(cursor) });

	return out;
}

/** The mentions still present in the text, plus links typed by hand (GitHub ones as `github`). */
export function finalMentions(body: string, picked: readonly Mention[]): Mention[] {
	const kept = picked.filter((mention) => body.includes(mentionToken(mention)));
	const seen = new Set(kept.map((mention) => `${mention.kind}:${mention.ref}`));
	const links: Mention[] = [];

	for (const match of body.matchAll(URL_PATTERN)) {
		const url = match[0];
		const kind: MentionKind = /^https:\/\/github\.com\//.test(url) ? 'github' : 'link';

		if (seen.has(`${kind}:${url}`) || seen.has(`github:${url}`)) continue;
		seen.add(`${kind}:${url}`);
		links.push({ kind, ref: url, label: url.slice(0, 200), workspace_id: null });
	}

	return [...kept, ...links].slice(0, 50);
}

export function fromResult(result: MentionResultResponse): Mention {
	return {
		kind: result.kind,
		ref: result.ref,
		label: result.label.slice(0, 200),
		workspace_id: result.workspace_id ?? null
	};
}

/** The `@query` being typed right before the caret, if any. */
export function activeQuery(text: string, caret: number): { start: number; query: string } | null {
	const before = text.slice(0, caret);
	const match = /(^|\s)@([^\s@]{0,40})$/.exec(before);

	if (match === null) return null;

	return { start: caret - (match[2]?.length ?? 0) - 1, query: match[2] ?? '' };
}

/** Puts `@label ` where the `@query` was; returns the text and the new caret. */
export function insertMention(
	text: string,
	at: { start: number; query: string },
	mention: Mention
): { text: string; caret: number } {
	const token = `${mentionToken(mention)} `;
	const end = at.start + 1 + at.query.length;

	return {
		text: text.slice(0, at.start) + token + text.slice(end),
		caret: at.start + token.length
	};
}

export const MENTION_LABEL: Record<MentionKind, string> = {
	user: 'People',
	task: 'Tasks',
	sprint: 'Sprints',
	doc: 'Docs',
	list: 'Lists',
	github: 'GitHub',
	link: 'Links'
};

/** `Today`, `Yesterday` or a date, for the day dividers. */
export function dayLabel(iso: string, now: Date): string {
	const day = iso.slice(0, 10);
	const today = now.toISOString().slice(0, 10);
	const yesterday = new Date(now.getTime() - 86_400_000).toISOString().slice(0, 10);

	if (day === today) return 'Today';
	if (day === yesterday) return 'Yesterday';

	return new Date(iso).toLocaleDateString(undefined, {
		weekday: 'long',
		month: 'long',
		day: 'numeric'
	});
}

/** Messages from the same person within five minutes are drawn as one group. */
export function continues(
	previous: { author_id: string | null; created_at: string } | undefined,
	message: { author_id: string | null; created_at: string }
): boolean {
	if (previous === undefined || previous.author_id !== message.author_id) return false;
	if (previous.created_at.slice(0, 10) !== message.created_at.slice(0, 10)) return false;

	return Date.parse(message.created_at) - Date.parse(previous.created_at) < 5 * 60_000;
}
