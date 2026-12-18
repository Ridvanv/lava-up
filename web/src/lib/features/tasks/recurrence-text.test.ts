import { describe, expect, it } from 'vitest';
import { describeRecurrence, recurrenceRequest } from './recurrence-text';

const rule = {
	every: 1,
	unit: 'day',
	weekdays: null,
	month_day: null,
	mode: 'on_schedule'
} as const;

describe('describeRecurrence', () => {
	it('names simple rules', () => {
		expect(describeRecurrence(rule)).toBe('Daily');
		expect(describeRecurrence({ ...rule, every: 3, unit: 'month' })).toBe('Every 3 months');
	});

	it('lists weekdays and the day of the month', () => {
		expect(describeRecurrence({ ...rule, every: 2, unit: 'week', weekdays: [3, 1] })).toBe(
			'Every 2 weeks on Mon, Wed'
		);
		expect(describeRecurrence({ ...rule, unit: 'month', month_day: 22 })).toBe(
			'Monthly on the 22nd'
		);
		expect(describeRecurrence({ ...rule, unit: 'month', month_day: 11 })).toBe(
			'Monthly on the 11th'
		);
	});

	it('marks rules that repeat when the task is done', () => {
		expect(describeRecurrence({ ...rule, unit: 'week', mode: 'on_complete' })).toBe(
			'Weekly, when done'
		);
	});
});

describe('recurrenceRequest', () => {
	it('keeps weekdays only for weekly rules and clamps the interval', () => {
		const base = { weekdays: [5, 1], monthDay: 3, onComplete: false, copySubtasks: true };

		expect(recurrenceRequest({ ...base, every: 0, unit: 'week' })).toEqual({
			every: 1,
			unit: 'week',
			mode: 'on_schedule',
			weekdays: [1, 5],
			month_day: null,
			copy_subtasks: true
		});
		expect(
			recurrenceRequest({ ...base, every: 150, unit: 'month', onComplete: true })
		).toMatchObject({
			every: 99,
			mode: 'on_complete',
			weekdays: null,
			month_day: 3
		});
	});
});
