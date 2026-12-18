import { describe, expect, it } from 'vitest';
import type { PlannerMemberResponse, PlannerTaskResponse, TimeOffResponse } from '@lavaup/sdk/rest';
import {
	countWorkDays,
	dailyCapacity,
	formatMinutes,
	loadLevel,
	memberLoad,
	rangeOf,
	taskMinutesOn,
	toggleDay,
	worksOn
} from './workload';

const member: PlannerMemberResponse = {
	user_id: 'u1',
	display_name: 'Ada',
	weekly_capacity_minutes: 2400,
	work_days: 31
};

function task(overrides: Partial<PlannerTaskResponse>): PlannerTaskResponse {
	return {
		id: 't1',
		key: 'WEB-1',
		title: 'Task',
		workspace_id: 's1',
		space_name: 'Space',
		group_id: 'g1',
		list_name: 'List',
		status_name: 'To do',
		status_color: '#888888',
		status_category: 'not_started',
		priority: null,
		start_date: null,
		due_date: null,
		time_estimate_minutes: null,
		story_points: null,
		assignee_ids: ['u1'],
		...overrides
	};
}

const off: TimeOffResponse = {
	id: 'o1',
	user_id: 'u1',
	start_date: '2026-12-16',
	end_date: '2026-12-16',
	kind: 'vacation',
	note: null
};

describe('work days', () => {
	it('reads the weekday mask', () => {
		expect(countWorkDays(31)).toBe(5);
		expect(worksOn(31, '2026-12-14')).toBe(true); // Monday
		expect(worksOn(31, '2026-12-19')).toBe(false); // Saturday
		expect(toggleDay(31, 5)).toBe(63);
	});
});

describe('rangeOf', () => {
	it('starts on Monday', () => {
		const range = rangeOf('2026-12-17', 'week');

		expect(range.from).toBe('2026-12-14');
		expect(range.to).toBe('2026-12-20');
		expect(range.days).toHaveLength(7);
	});
});

describe('capacity and load', () => {
	it('spreads weekly capacity over working days, none on time off', () => {
		expect(dailyCapacity(member, [], '2026-12-14')).toBe(480);
		expect(dailyCapacity(member, [], '2026-12-19')).toBe(0);
		expect(dailyCapacity(member, [off], '2026-12-16')).toBe(0);
	});

	it('splits an estimate over working days and assignees', () => {
		const item = task({
			start_date: '2026-12-14',
			due_date: '2026-12-20',
			time_estimate_minutes: 600,
			assignee_ids: ['u1', 'u2']
		});

		expect(taskMinutesOn(item, member, '2026-12-15')).toBe(60);
		expect(taskMinutesOn(item, member, '2026-12-19')).toBe(0);
	});

	it('marks overload', () => {
		const item = task({ due_date: '2026-12-15', time_estimate_minutes: 600 });
		const [monday, tuesday] = memberLoad(member, [item], [], ['2026-12-14', '2026-12-15']);

		expect(monday && loadLevel(monday)).toBe('none');
		expect(tuesday && loadLevel(tuesday)).toBe('over');
	});

	it('formats minutes', () => {
		expect(formatMinutes(90)).toBe('1h 30m');
		expect(formatMinutes(120)).toBe('2h');
		expect(formatMinutes(30)).toBe('30m');
	});
});
