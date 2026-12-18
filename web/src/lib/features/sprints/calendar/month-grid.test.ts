import { describe, expect, it } from 'vitest';
import { addDays, daysBetween, monthGrid, shiftMonth } from './month-grid';

describe('month grid', () => {
	it('starts on Monday and covers six weeks', () => {
		const grid = monthGrid('2026-11'); // 1 Nov 2026 is a Sunday

		expect(grid).toHaveLength(42);
		expect(grid[0]?.iso).toBe('2026-10-26');
		expect(grid[6]).toMatchObject({ iso: '2026-11-01', inMonth: true, weekend: true });
	});

	it('shifts months and days across boundaries', () => {
		expect(shiftMonth('2026-12', 1)).toBe('2027-01');
		expect(addDays('2026-11-30', 1)).toBe('2026-12-01');
		expect(daysBetween('2026-11-29', '2026-12-01')).toEqual([
			'2026-11-29',
			'2026-11-30',
			'2026-12-01'
		]);
	});
});
