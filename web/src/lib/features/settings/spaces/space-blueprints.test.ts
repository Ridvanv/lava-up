import { describe, expect, it } from 'vitest';
import { BLUEPRINTS, firstSprintDates, planLists } from './space-blueprints';

const software = BLUEPRINTS[0];

describe('planLists', () => {
	it('builds unique keys from the space and list names', () => {
		if (software === undefined) throw new Error('missing blueprint');
		expect(planLists('Web', software, ['WP'])).toEqual([
			{ name: 'Product', key: 'WP2' },
			{ name: 'Bugs', key: 'WB' }
		]);
	});
});

describe('firstSprintDates', () => {
	it('starts on the next Monday and lasts two weeks', () => {
		expect(firstSprintDates('2026-12-12')).toEqual({ start: '2026-12-14', end: '2026-12-27' });
		expect(firstSprintDates('2026-12-14')).toEqual({ start: '2026-12-14', end: '2026-12-27' });
	});
});
