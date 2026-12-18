import { describe, expect, it } from 'vitest';
import { decodeMentions, encodeMentions, insertMention, mentionQuery } from './mention-text';

const ana = { user_id: 'u1', display_name: 'Ana' };
const anaMaria = { user_id: 'u2', display_name: 'Ana Maria' };

describe('mentionQuery', () => {
	it('finds the @word before the caret', () => {
		expect(mentionQuery('hi @an', 6)).toEqual({ start: 3, query: 'an' });
		expect(mentionQuery('@', 1)).toEqual({ start: 0, query: '' });
		expect(mentionQuery('hi @ana mar', 11)).toEqual({ start: 3, query: 'ana mar' });
	});

	it('ignores e-mail addresses and finished text', () => {
		expect(mentionQuery('mail me@x', 9)).toBeNull();
		expect(mentionQuery('hi there', 8)).toBeNull();
	});
});

describe('insertMention', () => {
	it('replaces the query with the name', () => {
		expect(insertMention('hi @an!', 3, 6, ana)).toEqual({ text: 'hi @Ana !', caret: 8 });
	});
});

describe('encodeMentions', () => {
	it('uses the backend syntax, longest name first', () => {
		expect(encodeMentions('@Ana Maria and @Ana', [ana, anaMaria])).toBe('<@u2> and <@u1>');
	});
});

describe('decodeMentions', () => {
	it('shows names for editing', () => {
		expect(decodeMentions('<@u2> and <@u1>', [ana, anaMaria])).toBe('@Ana Maria and @Ana');
	});
});
