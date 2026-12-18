import { describe, expect, it } from 'vitest';
import type { PlanningItemResponse, PlanningMemberResponse } from '@lavaup/sdk/rest';
import { makeTask } from '#lib/testing/fixtures.js';
import { calculatePlanning } from './planning-calc';
import {
	addMonths,
	capacityGrid,
	formatEuro,
	formatMinutes,
	groupByMonth,
	loadTone,
	monthCapacity,
	parseDuration,
	workingDays
} from './planning';

const member = (user_id: string, hours = 40): PlanningMemberResponse => ({
	user_id,
	display_name: user_id,
	work_days: 31,
	weekly_capacity_minutes: hours * 60
});

const item = (
	planned_month: string | null,
	estimate_minutes: number,
	assignees: string[] = []
): PlanningItemResponse => ({
	task: makeTask({
		assignees: assignees.map((user_id) => ({ user_id, display_name: user_id }))
	}),
	planned_month,
	estimate_minutes,
	tracked_seconds: 0,
	sprint: null
});

describe('months', () => {
	it('counts working days', () => {
		expect(workingDays('2026-04-01')).toBe(22);
		expect(workingDays('2026-05-01')).toBe(21);
		expect(workingDays('2026-02-01')).toBe(20);
	});

	it('moves across years', () => {
		expect(addMonths('2026-11-01', 2)).toBe('2027-01-01');
		expect(addMonths('2026-01-01', -1)).toBe('2025-12-01');
	});

	it('gives a member capacity per month (ClickUp: 176h at 40h a week in April)', () => {
		expect(monthCapacity(member('a'), '2026-04-01')).toBe(176 * 60);
		expect(monthCapacity(member('b', 16), '2026-04-01') / 60).toBeCloseTo(70.4);
	});
});

describe('groupByMonth', () => {
	it('orders months and puts unplanned work last', () => {
		const groups = groupByMonth(
			[item('2026-11-01', 0), item(null, 0), item('2026-10-01', 0)],
			['2026-12-01']
		);

		expect(groups.map((group) => group.month)).toEqual([
			'2026-10-01',
			'2026-11-01',
			'2026-12-01',
			null
		]);
	});
});

describe('capacityGrid', () => {
	it('splits estimates over assignees and keeps unassigned work apart', () => {
		const grid = capacityGrid(
			[item('2026-04-01', 600, ['a', 'b']), item('2026-04-01', 120), item('2026-05-01', 60, ['a'])],
			[member('a'), member('b')],
			['2026-04-01', '2026-05-01']
		);

		expect(grid.get('a')?.get('2026-04-01')?.planned).toBe(300);
		expect(grid.get('b')?.get('2026-04-01')?.planned).toBe(300);
		expect(grid.get(null)?.get('2026-04-01')).toEqual({ capacity: 0, planned: 120, tasks: 1 });
		expect(grid.get('a')?.get('2026-05-01')?.tasks).toBe(1);
	});

	it('colours load', () => {
		expect(loadTone(50, 100)).toBe('ok');
		expect(loadTone(90, 100)).toBe('high');
		expect(loadTone(111, 100)).toBe('over');
		expect(loadTone(0, 0)).toBe('empty');
	});
});

describe('formatting', () => {
	it('formats durations and money like ClickUp', () => {
		expect(formatMinutes(57 * 60 + 15)).toBe('57h 15m');
		expect(formatMinutes(43 * 60)).toBe('43h');
		expect(formatEuro(10000)).toBe('10.000 €');
	});

	it('parses durations', () => {
		expect(parseDuration('57h 15m')).toBe(3435);
		expect(parseDuration('90m')).toBe(90);
		expect(parseDuration('1,5')).toBe(90);
		expect(parseDuration('abc')).toBeNull();
	});
});

describe('footer calculations', () => {
	const row = (
		tracked: number,
		estimate: number,
		price: number | null,
		people = 0
	): PlanningItemResponse => ({
		task: makeTask({
			assignees: Array.from({ length: people }, (_, index) => ({
				user_id: `u${String(index)}`,
				display_name: `u${String(index)}`
			})),
			fields: price === null ? [] : [{ field_id: 'price', kind: 'number', value: price }]
		}),
		planned_month: '2026-11-01',
		estimate_minutes: estimate,
		tracked_seconds: tracked,
		sprint: null
	});
	const items = [row(3600, 120, 10000, 1), row(0, 60, null), row(7200, 0, 2500, 2)];

	it('sums, averages and bounds time and number columns', () => {
		expect(calculatePlanning(items, 'tracked', 'sum')).toBe('3h');
		expect(calculatePlanning(items, 'tracked', 'average')).toBe('1h 30m');
		expect(calculatePlanning(items, 'estimate', 'max')).toBe('2h');
		expect(calculatePlanning(items, 'field:price', 'min')).toBe(formatEuro(2500));
		expect(calculatePlanning(items, 'field:price', 'none')).toBeNull();
	});

	it('counts filled and empty cells', () => {
		expect(calculatePlanning(items, 'assignee', 'filled')).toBe('2');
		expect(calculatePlanning(items, 'field:price', 'empty')).toBe('1');
		expect(calculatePlanning(items, 'tracked', 'empty')).toBe('1');
	});
});
