import { describe, expect, it } from 'vitest';
import {
	activeShortcode,
	emojiKey,
	insertAt,
	isJumbo,
	keyOfId,
	searchEmoji,
	splitEmoji
} from './emoji-text';

const ids = new Map(
	['1f44d', '2764-fe0f', '1f600', '0031-fe0f-20e3', '00a9-fe0f'].map((id) => [keyOfId(id), id])
);

describe('emoji text', () => {
	it('keys ignore the variation selector', () => {
		expect(emojiKey('❤️')).toBe('2764');
		expect(keyOfId('2764-fe0f')).toBe('2764');
		expect(emojiKey('1️⃣')).toBe('0031-20e3');
	});

	it('splits known emoji out of text', () => {
		expect(splitEmoji('nice 👍 work ❤️', ids)).toEqual([
			{ type: 'text', text: 'nice ' },
			{ type: 'emoji', id: '1f44d', glyph: '👍' },
			{ type: 'text', text: ' work ' },
			{ type: 'emoji', id: '2764-fe0f', glyph: '❤️' }
		]);
	});

	it('leaves digits, text-style symbols and unknown emoji alone', () => {
		expect(splitEmoji('step 1 © 2026 ❤', ids)).toEqual([{ type: 'text', text: 'step 1 © 2026 ❤' }]);
		expect(splitEmoji('1️⃣', ids)).toEqual([{ type: 'emoji', id: '0031-fe0f-20e3', glyph: '1️⃣' }]);
		expect(splitEmoji('👍🏽', ids)).toEqual([{ type: 'text', text: '👍🏽' }]);
	});

	it('draws up to three lone emoji large', () => {
		expect(isJumbo(splitEmoji('👍 😀', ids))).toBe(true);
		expect(isJumbo(splitEmoji('👍👍👍👍', ids))).toBe(false);
		expect(isJumbo(splitEmoji('ok 👍', ids))).toBe(false);
	});

	it('finds the :shortcode being typed', () => {
		expect(activeShortcode('hi :thu', 7)).toEqual({ start: 3, query: 'thu' });
		expect(activeShortcode('hi :t', 5)).toBeNull();
		expect(activeShortcode('10:30', 5)).toBeNull();
		expect(insertAt('hi :thu', 3, 7, '👍')).toEqual({ text: 'hi 👍', caret: 5 });
	});

	it('ranks shortcode prefixes first', () => {
		const list = [
			{ name: 'Up arrow', shortcode: 'up_arrow', keywords: ['thumbs'] },
			{ name: 'Thumbs up', shortcode: 'thumbs_up', keywords: ['+1'] }
		];

		expect(searchEmoji(list, 'thumbs', 5).map((emoji) => emoji.shortcode)).toEqual([
			'thumbs_up',
			'up_arrow'
		]);
	});
});
