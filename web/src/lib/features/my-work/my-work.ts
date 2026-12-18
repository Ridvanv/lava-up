import type { TaskResponse } from '@lavaup/sdk/rest';

export type BucketId = 'overdue' | 'today' | 'week' | 'later' | 'none';

export const BUCKETS: readonly { id: BucketId; label: string }[] = [
	{ id: 'overdue', label: 'Overdue' },
	{ id: 'today', label: 'Today' },
	{ id: 'week', label: 'Next 7 days' },
	{ id: 'later', label: 'Later' },
	{ id: 'none', label: 'No due date' }
];

/** `YYYY-MM-DD` plus `days`, as a calendar date (UTC, so no day shifts). */
export function addDays(day: string, days: number): string {
	const date = new Date(`${day}T00:00:00Z`);

	date.setUTCDate(date.getUTCDate() + days);

	return date.toISOString().slice(0, 10);
}

/** Monday of the week `day` is in. */
export function weekStart(day: string): string {
	const weekday = new Date(`${day}T00:00:00Z`).getUTCDay();

	return addDays(day, -((weekday + 6) % 7));
}

export function isOpen(task: TaskResponse): boolean {
	return task.status.category === 'not_started' || task.status.category === 'active';
}

function bucketOf(due: string | null, today: string): BucketId {
	if (due === null) return 'none';
	const day = due.slice(0, 10);

	if (day < today) return 'overdue';
	if (day === today) return 'today';

	return day <= addDays(today, 7) ? 'week' : 'later';
}

/** ClickUp's "My Work": open tasks by due date, soonest first; empty buckets dropped. */
export function bucketTasks(
	tasks: readonly TaskResponse[],
	today: string
): { id: BucketId; label: string; tasks: TaskResponse[] }[] {
	const open = tasks
		.filter(isOpen)
		.toSorted((left, right) => (left.due_date ?? '9999').localeCompare(right.due_date ?? '9999'));

	return BUCKETS.map((bucket) => ({
		...bucket,
		tasks: open.filter((task) => bucketOf(task.due_date, today) === bucket.id)
	})).filter((bucket) => bucket.tasks.length > 0);
}

/** 5400 → "1h 30m"; 0 → "0m". */
export function formatSeconds(seconds: number): string {
	const minutes = Math.round(seconds / 60);
	const hours = Math.floor(minutes / 60);
	const rest = minutes % 60;

	if (hours === 0) return `${String(rest)}m`;

	return rest === 0 ? `${String(hours)}h` : `${String(hours)}h ${String(rest)}m`;
}

/** Seven days from `start` with their tracked seconds (missing days count as 0). */
export function weekDays(
	start: string,
	days: readonly { start: string; seconds: number }[]
): { day: string; seconds: number }[] {
	return Array.from({ length: 7 }, (_, index) => {
		const day = addDays(start, index);

		return {
			day,
			seconds: days
				.filter((item) => item.start.slice(0, 10) === day)
				.reduce((sum, item) => sum + item.seconds, 0)
		};
	});
}
