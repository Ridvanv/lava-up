import { Node, mergeAttributes } from '@tiptap/core';

/** A user id in `[@Name](user:<id>)`, the backend's Markdown for a doc mention. */
const MENTION =
	/^\[@([^\]\n]{1,120})\]\(user:([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\)/i;

/** The Markdown of one mention; `]` in a name is escaped so the link stays whole. */
export function mentionMarkdown(id: string, label: string): string {
	return `[@${label.replaceAll('\\', '\\\\').replaceAll(']', '\\]')}](user:${id})`;
}

/**
 * A person mentioned in a doc: an inline, atomic "@Name" chip that stores `id` and `label` (the
 * co-editing server allows exactly these) and is saved as `[@Name](user:<id>)`. Clicking one opens
 * the person's profile (the app shell listens for `[data-mention]`).
 */
export const DocMention = Node.create({
	name: 'mention',
	group: 'inline',
	inline: true,
	atom: true,
	selectable: false,

	addAttributes() {
		return {
			id: { default: null, parseHTML: (element) => element.getAttribute('data-user-id') },
			label: {
				default: '',
				parseHTML: (element) => element.textContent.replace(/^@/, '')
			}
		};
	},

	parseHTML() {
		return [{ tag: 'span[data-mention][data-user-id]' }];
	},

	renderHTML({ node, HTMLAttributes }) {
		const id = typeof node.attrs['id'] === 'string' ? node.attrs['id'] : '';
		const label = typeof node.attrs['label'] === 'string' ? node.attrs['label'] : '';

		return [
			'span',
			mergeAttributes(HTMLAttributes, {
				'data-mention': '',
				'data-user-id': id,
				id: null,
				label: null
			}),
			`@${label}`
		];
	},

	renderText({ node }) {
		return `@${typeof node.attrs['label'] === 'string' ? node.attrs['label'] : ''}`;
	},

	markdownTokenName: 'docMention',
	markdownTokenizer: {
		name: 'docMention',
		level: 'inline',
		start: (source: string) => source.indexOf('[@'),
		tokenize: (source: string) => {
			const match = MENTION.exec(source);

			if (match === null) return undefined;

			return {
				type: 'docMention',
				raw: match[0],
				text: (match[1] ?? '').replaceAll('\\]', ']').replaceAll('\\\\', '\\'),
				id: match[2] ?? ''
			};
		}
	},
	parseMarkdown: (token) => ({
		type: 'mention',
		attrs: {
			id: typeof token['id'] === 'string' ? token['id'] : null,
			label: typeof token.text === 'string' ? token.text : ''
		}
	}),
	renderMarkdown: (node) => {
		const attrs: Record<string, unknown> = node.attrs ?? {};
		const id = typeof attrs['id'] === 'string' ? attrs['id'] : '';
		const label = typeof attrs['label'] === 'string' ? attrs['label'] : '';

		return id === '' ? `@${label}` : mentionMarkdown(id, label);
	}
});

/** The "@query" right before the caret in a block's text, if any (`start` is the index of "@"). */
export function docMentionQuery(textBefore: string): { start: number; query: string } | null {
	const match = /(?:^|\s)@([^\s@[\]()]{0,30}(?: [^\s@[\]()]{0,30})?)$/u.exec(textBefore);

	if (match === null) return null;
	const query = match[1] ?? '';

	return { start: textBefore.length - query.length - 1, query };
}
