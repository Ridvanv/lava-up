import type { PlannerMemberResponse, PlannerTaskResponse, TimeOffResponse } from '@lavaup/sdk/rest';
import { addDays, weekStart } from '#lib/features/my-work/my-work.js';

export type Span = 'week' | 'two-weeks' | 'month';

export const SPANS: readonly { id: Span; label: string; days: number }[] = [
	{ id: 'week', label: 'Week', days: 7 },
	{ id: 'two-weeks', label: '2 weeks', days: 14 },
	{ id: 'month', label: '4 weeks', days: 28 }
];

export const WEEKDAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as const;

/** Monday = 0 … Sunday = 6 for a `YYYY-MM-DD` day. */
export function weekdayIndex(day: string): number {
	return (new Date(`${day}T00:00:00Z`).getUTCDay() + 6) % 7;
}

export function worksOn(workDays: number, day: string): boolean {
	return (workDays & (1 << weekdayIndex(day))) !== 0;
}

export function countWorkDays(workDays: number): number {
	let count = 0;

	for (let bit = 0; bit < 7; bit += 1) if ((workDays & (1 << bit)) !== 0) count += 1;

	return count;
}

export function toggleDay(workDays: number, index: number): number {
	return workDays ^ (1 << index);
}

/** Every day from `from` for `days` days. */
export function daysFrom(from: string, days: number): string[] {
	return Array.from({ length: days }, (_, index) => addDays(from, index));
}

/** The range the planner shows: always starts on a Monday. */
export function rangeOf(start: string, span: Span): { from: string; to: string; days: string[] } {
	const from = weekStart(start);
	const length = SPANS.find((item) => item.id === span)?.days ?? 7;
	const days = daysFrom(from, length);

	return { from, to: days.at(-1) ?? from, days };
}

export function timeOffOn(
	timeOff: readonly TimeOffResponse[],
	userId: string,
	day: string
): TimeOffResponse | null {
	return (
		timeOff.find(
			(item) => item.user_id === userId && item.start_date <= day && item.end_date >= day
		) ?? null
	);
}

/** Minutes someone can work that day: their weekly capacity over their working days. */
export function dailyCapacity(
	member: PlannerMemberResponse,
	timeOff: readonly TimeOffResponse[],
	day: string
): number {
	const workDays = countWorkDays(member.work_days);

	if (workDays === 0 || !worksOn(member.work_days, day)) return 0;
	if (timeOffOn(timeOff, member.user_id, day) !== null) return 0;

	return Math.round(member.weekly_capacity_minutes / workDays);
}

/** The days a task covers: start to due, or the one date it has. */
export function taskDays(task: PlannerTaskResponse): { start: string; end: string } | null {
	const start = task.start_date ?? task.due_date;
	const end = task.due_date ?? task.start_date;

	if (start === null || end === null) return null;

	return start <= end ? { start, end } : { start: end, end: start };
}

/**
 * Minutes of one task that fall on `day` for one assignee: the estimate is split evenly over the
 * assignees and over the days they work in the task's span (all its days if they work on none).
 */
export function taskMinutesOn(
	task: PlannerTaskResponse,
	member: PlannerMemberResponse,
	day: string
): number {
	const span = taskDays(task);
	const estimate = task.time_estimate_minutes ?? 0;

	if (span === null || estimate <= 0 || day < span.start || day > span.end) return 0;
	if (!task.assignee_ids.includes(member.user_id)) return 0;
	const all: string[] = [];

	for (let current = span.start; current <= span.end; current = addDays(current, 1)) {
		all.push(current);
		if (all.length > 400) break;
	}
	const working = all.filter((current) => worksOn(member.work_days, current));
	const spread = working.length > 0 ? working : all;

	if (!spread.includes(day)) return 0;

	return estimate / task.assignee_ids.length / spread.length;
}

export type DayLoad = {
	readonly day: string;
	readonly capacity: number;
	readonly planned: number;
	readonly tasks: readonly PlannerTaskResponse[];
	readonly off: TimeOffResponse | null;
	readonly working: boolean;
};

export function memberLoad(
	member: PlannerMemberResponse,
	tasks: readonly PlannerTaskResponse[],
	timeOff: readonly TimeOffResponse[],
	days: readonly string[]
): DayLoad[] {
	const mine = tasks.filter((task) => task.assignee_ids.includes(member.user_id));

	return days.map((day) => {
		const onDay = mine.filter((task) => {
			const span = taskDays(task);

			return span !== null && span.start <= day && span.end >= day;
		});

		return {
			day,
			capacity: dailyCapacity(member, timeOff, day),
			planned: onDay.reduce((total, task) => total + taskMinutesOn(task, member, day), 0),
			tasks: onDay,
			off: timeOffOn(timeOff, member.user_id, day),
			working: worksOn(member.work_days, day)
		};
	});
}

export type LoadLevel = 'none' | 'under' | 'near' | 'over' | 'off';

export function loadLevel(load: DayLoad): LoadLevel {
	if (load.off !== null || (!load.working && load.planned === 0)) return 'off';
	if (load.planned === 0) return 'none';
	if (load.capacity === 0 || load.planned > load.capacity) return 'over';

	return load.planned >= load.capacity * 0.85 ? 'near' : 'under';
}

/** `90` → `1h 30m`, `120` → `2h`, `0` → `0h`. */
export function formatMinutes(minutes: number): string {
	const rounded = Math.round(minutes);
	const hours = Math.floor(rounded / 60);
	const rest = rounded % 60;

	if (rest === 0) return `${hours}h`;

	return hours === 0 ? `${rest}m` : `${hours}h ${rest}m`;
}

export const TIME_OFF_LABEL = {
	vacation: 'Vacation',
	sick: 'Sick',
	holiday: 'Holiday',
	other: 'Away'
} as const;

export type DaySpan = { start: string; end: string };

export type DragMode = 'move' | 'start' | 'end';

/** A span dragged by `delta` days: moved whole, or one edge (never past the other). */
export function shiftSpan(span: DaySpan, mode: DragMode, delta: number): DaySpan {
	if (mode === 'move') return { start: addDays(span.start, delta), end: addDays(span.end, delta) };
	if (mode === 'start') {
		const start = addDays(span.start, delta);

		return { start: start > span.end ? span.end : start, end: span.end };
	}
	const end = addDays(span.end, delta);

	return { start: span.start, end: end < span.start ? span.start : end };
}

/** The date fields to save for a new span; a task with only one date keeps only one. */
export function datePatch(
	task: PlannerTaskResponse,
	span: DaySpan
): { start_date?: string; due_date?: string } {
	if (span.start === span.end) {
		if (task.start_date === null) return { due_date: span.end };
		if (task.due_date === null) return { start_date: span.start };
	}

	return { start_date: span.start, due_date: span.end };
}

export function withSpan(task: PlannerTaskResponse, span: DaySpan): PlannerTaskResponse {
	return { ...task, ...datePatch(task, span) };
}

/** Days from `from` to `day` (negative before it). */
export function dayOffset(from: string, day: string): number {
	return Math.round(
		(Date.parse(`${day}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000
	);
}

/**
 * Rows for bars so that bars that don't overlap share one. `start` and `end` are grid columns,
 * `end` exclusive. Greedy: earliest first, longest first on a tie.
 */
export function packLanes(items: readonly { id: string; start: number; end: number }[]): {
	lanes: Map<string, number>;
	count: number;
} {
	const ends: number[] = [];
	const lanes = new Map<string, number>();
	const sorted = [...items].sort((left, right) => left.start - right.start || right.end - left.end);

	for (const item of sorted) {
		let lane = ends.findIndex((end) => end <= item.start);

		if (lane === -1) {
			lane = ends.length;
			ends.push(item.end);
		} else ends[lane] = item.end;
		lanes.set(item.id, lane);
	}

	return { lanes, count: ends.length };
}
