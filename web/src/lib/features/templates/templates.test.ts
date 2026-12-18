import { describe, expect, it } from 'vitest';
import { itemsOf, parseItems } from './templates';

describe('templates', () => {
	it('reads item texts from a payload', () => {
		expect(
			itemsOf({ items: [{ text: 'One' }, { text: ' ' }, { nope: 1 }, { text: 'Two' }] })
		).toEqual(['One', 'Two']);
		expect(itemsOf(null)).toEqual([]);
		expect(itemsOf({ items: 'x' })).toEqual([]);
	});

	it('parses lines', () => {
		expect(parseItems(' a \n\n b\n')).toEqual(['a', 'b']);
		expect(parseItems('x\n'.repeat(300))).toHaveLength(200);
	});
});

describe('builder rows', () => {
	it('inserts, moves and cleans', async () => {
		const { cleanItems, draftItem, insertAfter, moveItem } = await import('./templates');
		const rows = [draftItem('a'), draftItem('b')];
		const inserted = insertAfter(rows, 0);

		expect(inserted.map((row) => row.text)).toEqual(['a', '', 'b']);
		expect(moveItem(rows, 1, -1).map((row) => row.text)).toEqual(['b', 'a']);
		expect(moveItem(rows, 0, -1).map((row) => row.text)).toEqual(['a', 'b']);
		expect(cleanItems([draftItem(' x '), draftItem('  ')])).toEqual(['x']);
	});

	it('searches name, description and items', async () => {
		const { matchesTemplate } = await import('./templates');
		const template = {
			name: 'Release',
			description: null,
			payload: { items: [{ text: 'Tag it' }] }
		};

		expect(matchesTemplate(template, 'tag')).toBe(true);
		expect(matchesTemplate(template, 'nope')).toBe(false);
		expect(matchesTemplate(template, ' ')).toBe(true);
	});
});
