import { describe, expect, it } from 'vitest';
import { fitCount } from './fit.js';

describe('fitCount', () => {
	it('shows everything when it all fits, without reserving room for a badge', () => {
		expect(fitCount([40, 40, 40], 132, 6, 24)).toBe(3);
		expect(fitCount([], 0, 6, 24)).toBe(0);
	});

	it('keeps room for the "+N" badge once something has to go', () => {
		// 40 + 6 + 40 = 86; plus 6 + 24 for the badge = 116.
		expect(fitCount([40, 40, 40], 120, 6, 24)).toBe(2);
		expect(fitCount([40, 40, 40], 115, 6, 24)).toBe(1);
	});

	it('shows only the badge when not even the first item fits next to it', () => {
		expect(fitCount([90, 20], 100, 6, 24)).toBe(0);
	});

	it('never skips an item to fit a later, narrower one', () => {
		expect(fitCount([20, 200, 10], 80, 6, 24)).toBe(1);
	});

	it('tolerates sub-pixel rounding', () => {
		expect(fitCount([40.3, 40.3], 86.4, 6, 24)).toBe(2);
	});
});
