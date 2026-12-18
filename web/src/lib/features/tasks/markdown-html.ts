import { renderMarkdown } from './markdown';

/** Markdown, plus the names of the people mentioned in it (a comment's `mentions`). */
export type MarkdownSource =
	| string
	| {
			readonly source: string;
			readonly mentions: readonly { user_id: string; display_name: string }[];
	  };

function render(input: MarkdownSource): string {
	if (typeof input === 'string') return renderMarkdown(input);

	return renderMarkdown(
		input.source,
		new Map(input.mentions.map((person) => [person.user_id, person.display_name]))
	);
}

/**
 * Svelte action: shows Markdown as HTML in the element. The HTML comes only from renderMarkdown, which
 * escapes raw HTML and filters links, so this is the one place task text is turned into markup.
 */
export function markdownHtml(node: HTMLElement, input: MarkdownSource) {
	node.innerHTML = render(input);

	return {
		update(next: MarkdownSource) {
			node.innerHTML = render(next);
		}
	};
}
