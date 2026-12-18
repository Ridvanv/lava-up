import { describe, expect, it } from 'vitest';
import { makeTask as task } from '#lib/testing/fixtures.js';
import { addDays, bucketTasks, formatSeconds, weekDays, weekStart } from './my-work';

describe('dates', () => {
	it('adds days across months', () => {
		expect(addDays('2026-11-30', 2)).toBe('2026-12-02');
	});

	it('finds the Monday of a week', () => {
		expect(weekStart('2026-12-12')).toBe('2026-12-07');
		expect(weekStart('2026-12-07')).toBe('2026-12-07');
		expect(weekStart('2026-12-13')).toBe('2026-12-07');
	});
});

describe('bucketTasks', () => {
	it('groups open tasks by due date and drops finished ones', () => {
		const today = '2026-12-12';
		const buckets = bucketTasks(
			[
				task({ id: 'a', due_date: '2026-12-10' }),
				task({ id: 'b', due_date: '2026-12-12' }),
				task({ id: 'c', due_date: '2026-12-15' }),
				task({ id: 'd', due_date: '2027-01-30' }),
				task({ id: 'e', due_date: null }),
				task({
					id: 'f',
					due_date: '2026-12-10',
					status: { id: 's', name: 'Done', color: '#000000', category: 'completed' }
				})
			],
			today
		);

		expect(buckets.map((bucket) => [bucket.id, bucket.tasks.map((item) => item.id)])).toEqual([
			['overdue', ['a']],
			['today', ['b']],
			['week', ['c']],
			['later', ['d']],
			['none', ['e']]
		]);
	});
});

describe('formatting', () => {
	it('formats seconds', () => {
		expect(formatSeconds(0)).toBe('0m');
		expect(formatSeconds(5400)).toBe('1h 30m');
		expect(formatSeconds(7200)).toBe('2h');
	});

	it('fills a week', () => {
		const days = weekDays('2026-12-07', [{ start: '2026-12-08T00:00:00Z', seconds: 60 }]);

		expect(days).toHaveLength(7);
		expect(days[1]).toEqual({ day: '2026-12-08', seconds: 60 });
		expect(days[0]?.seconds).toBe(0);
	});
});
