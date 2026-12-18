import type { RecurrenceRequest, RecurrenceResponse, Unit } from '@lavaup/sdk/rest';

/** ISO weekdays, 1 = Monday to 7 = Sunday, as the backend stores them. */
export const WEEKDAYS: readonly { readonly day: number; readonly short: string }[] = [
	{ day: 1, short: 'Mon' },
	{ day: 2, short: 'Tue' },
	{ day: 3, short: 'Wed' },
	{ day: 4, short: 'Thu' },
	{ day: 5, short: 'Fri' },
	{ day: 6, short: 'Sat' },
	{ day: 7, short: 'Sun' }
];

export const UNITS: readonly Unit[] = ['day', 'week', 'month', 'year'];

type Rule = Pick<RecurrenceResponse, 'every' | 'unit' | 'weekdays' | 'month_day' | 'mode'>;

/** 1st, 2nd, 3rd, 4th … 11th, 12th, 13th … 21st. */
function ordinal(value: number): string {
	const teen = value % 100 >= 11 && value % 100 <= 13;
	const suffix = teen ? 'th' : (['th', 'st', 'nd', 'rd'][value % 10] ?? 'th');

	return `${String(value)}${suffix}`;
}

/** "Daily", "Every 2 weeks on Mon, Wed", "Monthly on the 15th", plus "when done" for on-complete rules. */
export function describeRecurrence(rule: Rule): string {
	const base =
		rule.every === 1
			? { day: 'Daily', week: 'Weekly', month: 'Monthly', year: 'Yearly' }[rule.unit]
			: `Every ${String(rule.every)} ${rule.unit}s`;
	const days =
		rule.unit === 'week' && rule.weekdays !== null && rule.weekdays.length > 0
			? ` on ${WEEKDAYS.filter((item) => rule.weekdays?.includes(item.day))
					.map((item) => item.short)
					.join(', ')}`
			: '';
	const date =
		rule.unit === 'month' && rule.month_day !== null ? ` on the ${ordinal(rule.month_day)}` : '';

	return `${base}${days}${date}${rule.mode === 'on_complete' ? ', when done' : ''}`;
}

/** The request for a rule edited in the picker: weekdays only for weekly rules, a day only for monthly. */
export function recurrenceRequest(rule: {
	every: number;
	unit: Unit;
	weekdays: readonly number[];
	monthDay: number | null;
	onComplete: boolean;
	copySubtasks: boolean;
}): RecurrenceRequest {
	return {
		every: Math.min(99, Math.max(1, Math.round(rule.every))),
		unit: rule.unit,
		mode: rule.onComplete ? 'on_complete' : 'on_schedule',
		weekdays: rule.unit === 'week' && rule.weekdays.length > 0 ? [...rule.weekdays].sort() : null,
		month_day: rule.unit === 'month' ? rule.monthDay : null,
		copy_subtasks: rule.copySubtasks
	};
}
