import type { PlanningItemResponse, PlanningMemberResponse } from '@lavaup/sdk/rest';

/**
 * Planning (ClickUp "Planning V2"): a workspace's work per month and how much of each member's
 * capacity it takes. Months are `YYYY-MM-01` strings; durations are minutes unless named seconds.
 */

/** Month pill colours, one per calendar month (design tokens first, then mixed tints). */
const MONTH_TONES = [
	'var(--color-lava2)',
	'var(--color-info)',
	'var(--color-ok)',
	'var(--color-warn)',
	'var(--color-bad)',
	'color-mix(in oklch, var(--color-lava) 60%, var(--color-info))',
	'color-mix(in oklch, var(--color-ok) 60%, var(--color-info))',
	'color-mix(in oklch, var(--color-warn) 60%, var(--color-bad))',
	'color-mix(in oklch, var(--color-lava2) 55%, var(--color-bad))',
	'color-mix(in oklch, var(--color-info) 55%, var(--color-ok))',
	'color-mix(in oklch, var(--color-warn) 55%, var(--color-ok))',
	'color-mix(in oklch, var(--color-lava) 50%, var(--color-bad))'
] as const;

export type MonthGroup = {
	/** `YYYY-MM-01`, or null for tasks without a month. */
	readonly month: string | null;
	readonly items: PlanningItemResponse[];
};

export function monthKey(year: number, monthIndex: number): string {
	const date = new Date(Date.UTC(year, monthIndex, 1));

	return `${String(date.getUTCFullYear())}-${String(date.getUTCMonth() + 1).padStart(2, '0')}-01`;
}

/** The month a date (`YYYY-MM-DD`) falls in. */
export function monthOf(iso: string): string {
	return `${iso.slice(0, 7)}-01`;
}

export function addMonths(month: string, count: number): string {
	return monthKey(Number(month.slice(0, 4)), Number(month.slice(5, 7)) - 1 + count);
}

/** `count` consecutive months starting at `from`. */
export function monthRange(from: string, count: number): string[] {
	return Array.from({ length: count }, (_, index) => addMonths(from, index));
}

export function monthLabel(month: string, style: 'long' | 'short' = 'long'): string {
	const date = new Date(`${month}T00:00:00Z`);

	return date.toLocaleDateString('en-GB', { month: style, year: 'numeric', timeZone: 'UTC' });
}

export function monthName(month: string): string {
	return new Date(`${month}T00:00:00Z`).toLocaleDateString('en-GB', {
		month: 'long',
		timeZone: 'UTC'
	});
}

export function monthTone(month: string | null): string {
	if (month === null) return 'var(--color-ink3)';

	return MONTH_TONES[(Number(month.slice(5, 7)) - 1) % MONTH_TONES.length] ?? MONTH_TONES[0];
}

/** Monday to Friday days in the month. */
export function workingDays(month: string): number {
	const year = Number(month.slice(0, 4));
	const index = Number(month.slice(5, 7)) - 1;
	const days = new Date(Date.UTC(year, index + 1, 0)).getUTCDate();
	let count = 0;

	for (let day = 1; day <= days; day += 1) {
		const weekday = new Date(Date.UTC(year, index, day)).getUTCDay();

		if (weekday !== 0 && weekday !== 6) count += 1;
	}

	return count;
}

/** Weeks of work in the month (working days / 5, rounded). */
export function workingWeeks(month: string): number {
	return Math.round(workingDays(month) / 5);
}

/** A member's capacity for the month, in minutes. */
export function monthCapacity(member: PlanningMemberResponse, month: string): number {
	return Math.round((member.weekly_capacity_minutes / 5) * workingDays(month));
}

/** The whole team's capacity for the month, in minutes. */
export function teamCapacity(members: readonly PlanningMemberResponse[], month: string): number {
	return members.reduce((total, member) => total + monthCapacity(member, month), 0);
}

/**
 * Groups items by month, oldest first; tasks without a month come last. Every month in
 * `include` gets a group even when it is empty (so work can be planned into it).
 */
export function groupByMonth(
	items: readonly PlanningItemResponse[],
	include: readonly string[] = []
): MonthGroup[] {
	const months = new Map<string, PlanningItemResponse[]>();

	for (const month of include) months.set(month, []);
	const unplanned: PlanningItemResponse[] = [];

	for (const item of items) {
		if (item.planned_month === null) {
			unplanned.push(item);
			continue;
		}
		const bucket = months.get(item.planned_month) ?? [];

		bucket.push(item);
		months.set(item.planned_month, bucket);
	}
	const groups: MonthGroup[] = [...months.entries()]
		.sort(([left], [right]) => left.localeCompare(right))
		.map(([month, list]) => ({ month, items: list }));

	if (unplanned.length > 0) groups.push({ month: null, items: unplanned });

	return groups;
}

export type CapacityCell = {
	readonly capacity: number;
	readonly planned: number;
	readonly tasks: number;
};

/**
 * Planned minutes per member and month: each task's estimate (task and subtasks) split evenly
 * over its assignees. Tasks without assignees go to the `null` key ("Unassigned").
 */
export function capacityGrid(
	items: readonly PlanningItemResponse[],
	members: readonly PlanningMemberResponse[],
	months: readonly string[]
): Map<string | null, Map<string, CapacityCell>> {
	const grid = new Map<string | null, Map<string, CapacityCell>>();
	const cell = (person: string | null, month: string): CapacityCell => {
		const member = members.find((candidate) => candidate.user_id === person);

		return (
			grid.get(person)?.get(month) ?? {
				capacity: member === undefined ? 0 : monthCapacity(member, month),
				planned: 0,
				tasks: 0
			}
		);
	};
	const put = (person: string | null, month: string, value: CapacityCell) => {
		const row = grid.get(person) ?? new Map<string, CapacityCell>();

		row.set(month, value);
		grid.set(person, row);
	};

	for (const person of [...members.map((member) => member.user_id), null])
		for (const month of months) put(person, month, cell(person, month));

	for (const item of items) {
		const month = item.planned_month;

		if (month === null || !months.includes(month)) continue;
		const people = item.task.assignees.map((person) => person.user_id);
		const share =
			people.length === 0 ? item.estimate_minutes : item.estimate_minutes / people.length;

		for (const person of people.length === 0 ? [null] : people) {
			const current = cell(person, month);

			put(person, month, {
				...current,
				planned: current.planned + share,
				tasks: current.tasks + 1
			});
		}
	}

	return grid;
}

/** How full a cell is: drives its colour (ClickUp: green fits, amber nearly full, red over). */
export function loadTone(planned: number, capacity: number): 'empty' | 'ok' | 'high' | 'over' {
	if (capacity <= 0) return planned > 0 ? 'over' : 'empty';
	const ratio = planned / capacity;

	if (ratio > 1) return 'over';
	if (ratio >= 0.85) return 'high';

	return 'ok';
}

/** `57h 15m`, `43h`, `45m`; `0h` for nothing. */
export function formatMinutes(minutes: number): string {
	const total = Math.round(minutes);
	const hours = Math.floor(total / 60);
	const rest = total % 60;

	if (hours === 0) return rest === 0 ? '0h' : `${String(rest)}m`;

	return rest === 0 ? `${String(hours)}h` : `${String(hours)}h ${String(rest)}m`;
}

/** Hours with at most one decimal (`70.4h`). */
export function formatHours(minutes: number): string {
	const hours = Math.round((minutes / 60) * 10) / 10;

	return `${hours.toLocaleString('en-GB', { maximumFractionDigits: 1 })}h`;
}

/** Euro amounts the Dutch way, as in ClickUp: `10.000 €`. */
export function formatEuro(amount: number): string {
	return `${amount.toLocaleString('nl-NL', { maximumFractionDigits: 2 })} €`;
}

/** Parses "57h 15m", "4h", "90m", "1.5" (hours) into minutes; null when unreadable. */
export function parseDuration(raw: string): number | null {
	const text = raw.trim().toLowerCase().replace(',', '.');

	if (text === '') return null;
	const plain = Number(text);

	if (!Number.isNaN(plain)) return Math.round(plain * 60);
	const match = /^(?:(\d+(?:\.\d+)?)\s*h)?\s*(?:(\d+)\s*m)?$/.exec(text);

	if (match === null || (match[1] === undefined && match[2] === undefined)) return null;

	return Math.round(Number(match[1] ?? 0) * 60 + Number(match[2] ?? 0));
}
