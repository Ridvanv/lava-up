import { describe, expect, it } from 'vitest';
import { isSafeHref, renderMarkdown } from './markdown';

describe('renderMarkdown', () => {
	it('renders headings, emphasis and lists', () => {
		const html = renderMarkdown('# Goal\n\nSome **bold** text.\n\n- first\n- second');

		expect(html).toContain('<h1>Goal</h1>');
		expect(html).toContain('<strong>bold</strong>');
		expect(html).toContain('<li>first</li>');
	});

	it('renders task list checkboxes', () => {
		expect(renderMarkdown('- [x] done\n- [ ] open')).toContain('type="checkbox"');
	});

	it('shows raw HTML as text instead of markup', () => {
		const html = renderMarkdown('<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>');

		expect(html).not.toContain('<script');
		expect(html).not.toContain('<img');
		expect(html).toContain('&lt;script&gt;');
	});

	it('does not render images from the source', () => {
		expect(renderMarkdown('![cat](https://example.com/cat.png)')).not.toContain('<img');
	});

	it('renders Markdown inside a link label instead of showing its source', () => {
		const html = renderMarkdown('[**docs**](https://example.com)');

		expect(html).toContain('<strong>docs</strong>');
		expect(html).not.toContain('**');
	});

	it('shows a task link as a chip with its key', () => {
		const html = renderMarkdown('- [**WEB-1**](task:WEB-1) – *Document flow*');

		expect(html).toContain('<span data-ref="task" data-task-key="WEB-1">WEB-1</span>');
		expect(html).toContain('<em>Document flow</em>');
	});

	it('drops emphasis wrapped around task links', () => {
		const html = renderMarkdown(
			'- **[**WEB-1**](task:WEB-1)**, **[**WEB-4**](task:WEB-4)**, **[**WEB-35**](task:WEB-35) hebben geen notes'
		);

		expect(html).not.toContain('*');
		expect(html).toContain('<span data-ref="task" data-task-key="WEB-35">WEB-35</span> hebben');
	});

	it('drops stars running between emphasised task links', () => {
		const html = renderMarkdown(
			'- [**WEB-1**](task:WEB-1)**, **[**WEB-4**](task:WEB-4)**, **[**WEB-35**](task:WEB-35) hebben geen notes'
		);

		expect(html).not.toContain('*');
		expect(html).not.toContain('<strong>');
	});

	it('keeps bold that wraps a task link and closes later', () => {
		expect(renderMarkdown('**[WEB-1](task:WEB-1) is done**')).toContain('<strong>');
	});

	it('keeps ordinary bold text next to a task link', () => {
		expect(renderMarkdown('[WEB-1](task:WEB-1) is **done**')).toContain('<strong>done</strong>');
	});

	it('still escapes raw HTML inside a link label', () => {
		const html = renderMarkdown('[<img src=x onerror=alert(1)>](task:WEB-1)');

		expect(html).not.toContain('<img');
	});

	it('keeps safe links and drops unsafe ones', () => {
		const safe = renderMarkdown('[docs](https://github.com/acme/web)');

		expect(safe).toContain('href="https://github.com/acme/web"');
		expect(safe).toContain('rel="noopener noreferrer"');
		expect(renderMarkdown('[click](javascript:alert(1))')).not.toContain('href="javascript');
	});
});

describe('isSafeHref', () => {
	it('allows only http, https and mailto', () => {
		expect(isSafeHref('https://example.com')).toBe(true);
		expect(isSafeHref('mailto:a@example.com')).toBe(true);
		expect(isSafeHref('javascript:alert(1)')).toBe(false);
		expect(isSafeHref('/relative')).toBe(false);
	});

	it('shows mentions as names with the user id', () => {
		const id = '01a2221b-5629-722e-8592-909038549571';
		const html = renderMarkdown(`<@${id}> thoughts?`, new Map([[id, 'Pieter Iepsma']]));

		expect(html).toContain(`data-user-id="${id}">@Pieter Iepsma</span>`);
		expect(html).not.toContain('&lt;@');
		expect(renderMarkdown(`<@${id}>`)).toContain('@Unknown user');
	});
});
