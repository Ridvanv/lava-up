import { describe, expect, it } from 'vitest';
import { gridMinWidth } from './list-grid';

describe('gridMinWidth', () => {
	it('sums fixed columns and the minimum of flexible ones', () => {
		expect(gridMinWidth('44px minmax(220px,1fr) 116px 40px')).toBe(420);
	});

	it('adds the extra padding', () => {
		expect(gridMinWidth('40px minmax(200px, 1fr) 160px', 58)).toBe(458);
	});
});
