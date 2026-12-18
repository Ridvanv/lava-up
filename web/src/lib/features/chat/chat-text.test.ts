import { describe, expect, it } from 'vitest';
import type { Mention } from '@lavaup/sdk/rest';
import { activeQuery, continues, finalMentions, insertMention, segments } from './chat-text';

const task: Mention = { kind: 'task', ref: 't1', label: 'WEB-1 Login', workspace_id: 's1' };

describe('segments', () => {
	it('finds mentions and links', () => {
		const parts = segments('See @WEB-1 Login and https://a.dev/x.', [task]);

		expect(parts.map((part) => part.type)).toEqual(['text', 'mention', 'text', 'url', 'text']);
		expect(parts[3]).toEqual({ type: 'url', url: 'https://a.dev/x' });
	});

	it('leaves plain text alone', () => {
		expect(segments('hello', [])).toEqual([{ type: 'text', text: 'hello' }]);
	});
});

describe('finalMentions', () => {
	it('drops mentions removed from the text and adds links', () => {
		const found = finalMentions('done https://github.com/o/r/pull/2', [task]);

		expect(found).toEqual([
			{
				kind: 'github',
				ref: 'https://github.com/o/r/pull/2',
				label: 'https://github.com/o/r/pull/2',
				workspace_id: null
			}
		]);
	});
});

describe('typing a mention', () => {
	it('finds the @query before the caret', () => {
		expect(activeQuery('hi @we', 6)).toEqual({ start: 3, query: 'we' });
		expect(activeQuery('mail a@b', 8)).toBeNull();
	});

	it('inserts the token', () => {
		const at = { start: 3, query: 'we' };

		expect(insertMention('hi @we', at, task)).toEqual({ text: 'hi @WEB-1 Login ', caret: 16 });
	});
});

describe('continues', () => {
	it('groups quick messages by the same person', () => {
		const first = { author_id: 'a', created_at: '2026-12-12T10:00:00Z' };

		expect(continues(first, { author_id: 'a', created_at: '2026-12-12T10:03:00Z' })).toBe(true);
		expect(continues(first, { author_id: 'b', created_at: '2026-12-12T10:03:00Z' })).toBe(false);
		expect(continues(first, { author_id: 'a', created_at: '2026-12-12T10:09:00Z' })).toBe(false);
	});
});
