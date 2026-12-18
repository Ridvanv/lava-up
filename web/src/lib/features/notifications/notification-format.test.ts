import { describe, expect, it } from 'vitest';
import {
	badgeCount,
	dayGroup,
	describeNotification,
	inKindGroup,
	shortAgo,
	startsWithActor
} from './notification-format';

describe('describeNotification', () => {
	it('splits the stored title into what happened and the task', () => {
		expect(
			describeNotification({ kind: 'task_assigned', title: 'Fix login: you were assigned' })
		).toEqual({ action: 'assigned you to', subject: 'Fix login' });
		expect(describeNotification({ kind: 'comment_created', title: 'A: B: new comment' })).toEqual({
			action: 'commented on',
			subject: 'A: B'
		});
	});

	it('reads automation and plain titles', () => {
		expect(
			describeNotification({
				kind: 'automation_triggered',
				title: 'Automation 01ab notified you about Ship it'
			})
		).toEqual({ action: 'An automation notified you about', subject: 'Ship it' });
		expect(describeNotification({ kind: 'sprint_started', title: 'Sprint started' })).toEqual({
			action: 'started a sprint',
			subject: null
		});
	});
});

describe('grouping and labels', () => {
	const now = new Date(2026, 11, 12, 15, 0);

	it('puts timestamps into day sections', () => {
		expect(dayGroup(new Date(2026, 11, 12, 1).toISOString(), now)).toBe('Today');
		expect(dayGroup(new Date(2026, 11, 11, 23).toISOString(), now)).toBe('Yesterday');
		expect(dayGroup(new Date(2026, 11, 8).toISOString(), now)).toBe('This week');
		expect(dayGroup(new Date(2026, 10, 1).toISOString(), now)).toBe('Older');
	});

	it('shortens ages and caps the badge', () => {
		expect(shortAgo(new Date(now.getTime() - 20_000).toISOString(), now)).toBe('now');
		expect(shortAgo(new Date(now.getTime() - 5 * 60_000).toISOString(), now)).toBe('5m');
		expect(shortAgo(new Date(now.getTime() - 3 * 3_600_000).toISOString(), now)).toBe('3h');
		expect(badgeCount(7)).toBe('7');
		expect(badgeCount(140)).toBe('99+');
	});

	it('filters kinds and names actors only when there is one', () => {
		expect(inKindGroup('mention_created', 'mentions')).toBe(true);
		expect(inKindGroup('comment_created', 'mentions')).toBe(false);
		expect(inKindGroup('timer_reminder', 'all')).toBe(true);
		expect(startsWithActor('task_assigned', 'u1')).toBe(true);
		expect(startsWithActor('task_assigned', null)).toBe(false);
		expect(startsWithActor('timer_reminder', 'u1')).toBe(false);
	});
});
