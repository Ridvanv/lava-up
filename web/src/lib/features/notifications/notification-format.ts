import type { NotificationKind, NotificationResponse } from '@lavaup/sdk/rest';

/** What the notification is about, from the stored title ("<task>: you were assigned"). */
export type NotificationText = {
	/** What the actor did, read from the kind ("assigned you to"). */
	readonly action: string;
	/** The task, page or sprint title; `null` when the title carries none. */
	readonly subject: string | null;
};

const ACTIONS: Readonly<Record<NotificationKind, string>> = {
	task_assigned: 'assigned you to',
	task_status_changed: 'changed the status of',
	comment_created: 'commented on',
	mention_created: 'mentioned you in',
	sprint_started: 'started a sprint',
	sprint_completed: 'completed a sprint',
	checklist_item_assigned: 'assigned you a checklist item',
	recurring_occurrence_created: 'created a new occurrence of',
	timer_reminder: 'Your timer is still running on',
	automation_triggered: 'An automation notified you about'
};

/** Short labels for the kind filter on the notifications page. */
export const KIND_GROUPS = [
	{ id: 'all', label: 'All', kinds: null },
	{ id: 'mentions', label: 'Mentions', kinds: ['mention_created'] },
	{ id: 'assigned', label: 'Assigned', kinds: ['task_assigned', 'checklist_item_assigned'] },
	{ id: 'comments', label: 'Comments', kinds: ['comment_created'] },
	{
		id: 'updates',
		label: 'Updates',
		kinds: [
			'task_status_changed',
			'sprint_started',
			'sprint_completed',
			'recurring_occurrence_created',
			'timer_reminder',
			'automation_triggered'
		]
	}
] as const satisfies readonly {
	id: string;
	label: string;
	kinds: readonly NotificationKind[] | null;
}[];

export type KindGroupId = (typeof KIND_GROUPS)[number]['id'];

export function inKindGroup(kind: NotificationKind, group: KindGroupId): boolean {
	const kinds: readonly NotificationKind[] | null =
		KIND_GROUPS.find((item) => item.id === group)?.kinds ?? null;

	return kinds === null || kinds.includes(kind);
}

// The backend writes "<subject>: <what happened>"; automations write "... notified you about <task>".
const SUFFIX =
	/^(.*): (?:you were assigned|status changed|new comment|you were mentioned|new recurring occurrence|your timer is still running|an automation mentioned you)$/s;
const AUTOMATION = /^Automation \S+ notified you about (.*)$/s;

export function describeNotification(
	notification: Pick<NotificationResponse, 'kind' | 'title'>
): NotificationText {
	const { kind, title } = notification;
	const automation = AUTOMATION.exec(title);

	if (automation !== null)
		return { action: ACTIONS.automation_triggered, subject: automation[1] ?? null };
	if (title.endsWith(': an automation mentioned you')) {
		return { action: 'An automation mentioned you in', subject: SUFFIX.exec(title)?.[1] ?? null };
	}

	const match = SUFFIX.exec(title);

	return { action: ACTIONS[kind], subject: match?.[1] ?? null };
}

/** System notifications (no actor) read as a sentence of their own: no name in front. */
export function startsWithActor(kind: NotificationKind, actorId: string | null): boolean {
	return actorId !== null && kind !== 'timer_reminder';
}

export type DayGroup = 'Today' | 'Yesterday' | 'This week' | 'Older';

/** Which section of the notifications page a timestamp falls in, in the viewer's time zone. */
export function dayGroup(createdAt: string, now: Date = new Date()): DayGroup {
	const day = (date: Date) =>
		new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
	const days = Math.round((day(now) - day(new Date(createdAt))) / 86_400_000);

	if (days <= 0) return 'Today';
	if (days === 1) return 'Yesterday';
	if (days < 7) return 'This week';

	return 'Older';
}

/** "now", "5m", "3h", "2d", then a date ("Nov 28"). */
export function shortAgo(createdAt: string, now: Date = new Date()): string {
	const seconds = Math.max(0, (now.getTime() - Date.parse(createdAt)) / 1000);

	if (seconds < 60) return 'now';
	if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
	if (seconds < 86_400) return `${Math.floor(seconds / 3600)}h`;
	if (seconds < 7 * 86_400) return `${Math.floor(seconds / 86_400)}d`;

	return new Date(createdAt).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
}

/** The bell's badge: up to 99, then "99+". */
export function badgeCount(unread: number): string {
	return unread > 99 ? '99+' : String(unread);
}

/** The current time as RFC 3339, for optimistic `read_at` values. */
export function nowIso(): string {
	return new Date().toISOString();
}

export function unique<T>(values: readonly T[]): T[] {
	return [...new Set(values)];
}
