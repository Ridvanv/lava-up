import { Marked } from 'marked';

const SAFE_PROTOCOLS: readonly string[] = ['http:', 'https:', 'mailto:'];

function escapeHtml(value: string): string {
	return value
		.replaceAll('&', '&amp;')
		.replaceAll('<', '&lt;')
		.replaceAll('>', '&gt;')
		.replaceAll('"', '&quot;')
		.replaceAll("'", '&#39;');
}

/** A link keeps its address only when it is http(s) or mailto; anything else shows as plain text. */
export function isSafeHref(href: string): boolean {
	try {
		return SAFE_PROTOCOLS.includes(new URL(href).protocol);
	} catch {
		return false;
	}
}

/** Names for `<@user-id>` mentions, set only while one source is being rendered (parsing is synchronous). */
let people: ReadonlyMap<string, string> = new Map();

const USER_LINK = /^user:([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$/i;

const TASK_LINK = /^task:([A-Z][A-Z0-9]*-\d+)$/i;
const MENTION = /^<@([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})>/i;

// Markdown from task descriptions and comments. Raw HTML is shown as text, images are not loaded
// (the CSP allows no remote images), and links open in a new tab without a referrer.
const markdown = new Marked({
	gfm: true,
	breaks: true,
	extensions: [
		{
			// A comment mention (`<@user-id>`, the backend's syntax) shows as "@Name". It carries the user id
			// so it can link to a profile page once there is one.
			name: 'mention',
			level: 'inline',
			start: (source: string) => {
				const index = source.indexOf('<@');

				return index === -1 ? undefined : index;
			},
			tokenizer: (source: string) => {
				const match = MENTION.exec(source);

				return match === null
					? undefined
					: { type: 'mention', raw: match[0], text: match[1] ?? '' };
			},
			renderer: (token) => {
				const userId = typeof token.text === 'string' ? token.text : '';
				const name = people.get(userId) ?? 'Unknown user';

				return `<span data-mention data-user-id="${escapeHtml(userId)}">@${escapeHtml(name)}</span>`;
			}
		}
	],
	renderer: {
		html({ text }) {
			return escapeHtml(text);
		},
		image({ text }) {
			return escapeHtml(text);
		},
		link({ href, title, tokens }) {
			// The label is Markdown too (`[**WEB-1**](…)`): render it, never show its source.
			const label = this.parser.parseInline(tokens);
			// A doc mention, `[@Name](user:<id>)`: shown like a comment mention.
			const person = USER_LINK.exec(href);

			if (person !== null)
				return `<span data-mention data-user-id="${escapeHtml(person[1] ?? '')}">${label}</span>`;
			// A task reference, `[WEB-12](task:WEB-12)` (docs allow it): a chip with the task's key.
			const task = TASK_LINK.exec(href);

			if (task !== null)
				return `<span data-ref="task" data-task-key="${escapeHtml(task[1] ?? '')}">${label}</span>`;
			if (!isSafeHref(href)) return label;
			const titleAttribute = title ? ` title="${escapeHtml(title)}"` : '';

			return `<a href="${escapeHtml(href)}"${titleAttribute} target="_blank" rel="noopener noreferrer">${label}</a>`;
		}
	}
});

/** A task link with emphasis inside its label, `[**WEB-1**](task:WEB-1)`. */
const EMPHASISED_LABEL = /\[[*_]+[^\]*_]+[*_]+\]\(task:/;
/** Emphasis inside a task link's label, and star runs right before or after a task link. */
const STARS_AT_TASK_LINK =
	/\*+(?=\[[^\]]*\]\(task:)|(?<=\]\(task:[^)\s]+\))\*+|(?<=\[)[*_]+|[*_]+(?=\]\(task:)/g;

/**
 * Generated delivery documents bolded task keys and then linked them, leaving stars that cannot pair
 * up: `[**WEB-1**](task:WEB-1)**, **[**WEB-4**](task:WEB-4)`. On such a line the stars around and
 * inside task links are dropped, so the links read as plain `[WEB-1](task:WEB-1)`. Other lines,
 * including real bold around a link, are left as they are.
 */
export function plainTaskLinks(source: string): string {
	return source
		.split('\n')
		.map((line) => (EMPHASISED_LABEL.test(line) ? line.replace(STARS_AT_TASK_LINK, '') : line))
		.join('\n');
}

/** `mentions` names the people of `<@user-id>` mentions (a comment's `mentions`). */
export function renderMarkdown(
	source: string,
	mentions: ReadonlyMap<string, string> = new Map()
): string {
	people = mentions;
	try {
		return markdown.parse(plainTaskLinks(source), { async: false });
	} finally {
		people = new Map();
	}
}
