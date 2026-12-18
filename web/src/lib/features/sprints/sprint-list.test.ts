import { describe, expect, it } from 'vitest';
import { makeStatus, makeTask } from '#lib/testing/fixtures.js';
import { calculate, dueTone, formatRange, groupByStatus, sortTasks } from './sprint-list';

const status = (id: string, position: number) => makeStatus({ id, position, name: id });
const task = makeTask;

describe('calculate', () => {
	const tasks = [task({ story_points: 5 }), task({ story_points: 3 }), task({})];

	it('sums, averages and counts sprint points', () => {
		expect(calculate(tasks, 'points', 'sum')).toBe(8);
		expect(calculate(tasks, 'points', 'average')).toBe(4);
		expect(calculate(tasks, 'points', 'max')).toBe(5);
		expect(calculate(tasks, 'points', 'empty')).toBe(1);
		expect(calculate(tasks, 'points', 'none')).toBeNull();
		expect(calculate([], 'points', 'sum')).toBe(0);
	});
});

describe('sortTasks', () => {
	it('sorts by column with empty cells last', () => {
		const sorted = sortTasks(
			[
				task({ title: 'a', story_points: null }),
				task({ title: 'b', story_points: 2 }),
				task({ title: 'c', story_points: 8 })
			],
			{ column: 'points', direction: 'desc' }
		);

		expect(sorted.map((item) => item.title)).toEqual(['c', 'b', 'a']);
	});
});

describe('groupByStatus', () => {
	it('keeps status order and drops empty statuses', () => {
		const groups = groupByStatus(
			[status('done', 3), status('todo', 1), status('empty', 2)],
			[task({ status: { id: 'done', name: 'd', color: '', category: 'completed' } }), task({})]
		);

		expect(groups.map((group) => group.status.id)).toEqual(['todo', 'done']);
	});
});

describe('dates', () => {
	it('tones due dates and formats ranges', () => {
		expect(dueTone('2026-11-01', '2026-11-28', false)).toBe('overdue');
		expect(dueTone('2026-11-28', '2026-11-28', false)).toBe('today');
		expect(dueTone('2026-11-01', '2026-11-28', true)).toBe('normal');
		expect(formatRange('2026-11-10', '2026-11-23')).toBe('Nov 10–23');
		expect(formatRange('2026-11-28', '2026-12-11')).toBe('Nov 28–Dec 11');
	});
});
