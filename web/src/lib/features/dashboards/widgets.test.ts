import { describe, expect, it } from 'vitest';
import { formatSeconds, nextLayout, reflow } from './widgets';

const widget = (id: string, column: number, row: number, width: number, height = 4) => ({
	id,
	layout: { x: column, y: row, width, height }
});

describe('nextLayout', () => {
	it('fills the first free spot', () => {
		expect(nextLayout([], 6, 4)).toEqual({ x: 0, y: 0, width: 6, height: 4 });
		expect(nextLayout([widget('a', 0, 0, 6)], 6, 4)).toEqual({ x: 6, y: 0, width: 6, height: 4 });
		expect(nextLayout([widget('a', 0, 0, 12)], 6, 4)).toEqual({ x: 0, y: 4, width: 6, height: 4 });
	});
});

describe('reflow', () => {
	it('swaps widgets in reading order', () => {
		const placed = reflow([widget('a', 0, 0, 6), widget('b', 6, 0, 6)], { id: 'b', move: -1 });

		expect(placed.map((item) => [item.id, item.layout.x])).toEqual([
			['b', 0],
			['a', 6]
		]);
	});

	it('widens a widget and pushes the rest down', () => {
		const placed = reflow([widget('a', 0, 0, 6), widget('b', 6, 0, 6)], { id: 'a', width: 12 });

		expect(placed[1]?.layout).toEqual({ x: 0, y: 4, width: 6, height: 4 });
	});
});

it('formats seconds', () => {
	expect(formatSeconds(5400)).toBe('1h 30m');
	expect(formatSeconds(600)).toBe('10m');
});
