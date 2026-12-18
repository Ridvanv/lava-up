/** Month grid helpers for the Calendar view. Dates are calendar dates `YYYY-MM-DD` (UTC math, no shifts). */

export type CalendarDay = {
	readonly iso: string;
	readonly day: number;
	readonly inMonth: boolean;
	readonly weekend: boolean;
};

const iso = (date: Date) => date.toISOString().slice(0, 10);

export function parseDay(value: string): Date {
	return new Date(`${value}T00:00:00Z`);
}

export function addDays(value: string, days: number): string {
	const date = parseDay(value);

	date.setUTCDate(date.getUTCDate() + days);

	return iso(date);
}

/** `YYYY-MM` of a date. */
export function monthOf(value: string): string {
	return value.slice(0, 7);
}

export function shiftMonth(month: string, delta: number): string {
	const date = parseDay(`${month}-01`);

	date.setUTCMonth(date.getUTCMonth() + delta);

	return iso(date).slice(0, 7);
}

/** 6 weeks × 7 days, Monday first, covering the month. */
export function monthGrid(month: string): CalendarDay[] {
	const first = parseDay(`${month}-01`);
	const offset = (first.getUTCDay() + 6) % 7; // Monday = 0
	const start = addDays(`${month}-01`, -offset);

	return Array.from({ length: 42 }, (_, index) => {
		const value = addDays(start, index);
		const date = parseDay(value);
		const weekday = date.getUTCDay();

		return {
			iso: value,
			day: date.getUTCDate(),
			inMonth: monthOf(value) === month,
			weekend: weekday === 0 || weekday === 6
		};
	});
}

const MONTH_TITLE = new Intl.DateTimeFormat('en-US', {
	month: 'long',
	year: 'numeric',
	timeZone: 'UTC'
});

export function monthTitle(month: string): string {
	return MONTH_TITLE.format(parseDay(`${month}-01`));
}

/** Every day from `start` to `end` inclusive. */
export function daysBetween(start: string, end: string): string[] {
	const days: string[] = [];

	for (let day = start; day <= end; day = addDays(day, 1)) days.push(day);

	return days;
}
