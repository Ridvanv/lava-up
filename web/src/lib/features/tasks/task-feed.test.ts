import { describe, expect, it } from 'vitest';
import type { ActivityResponse, CommentResponse } from '@lavaup/sdk/rest';
import { buildFeed, dayLabel } from './task-feed';

const now = new Date(2026, 11, 4, 12);
const comment: CommentResponse = {
	id: 'c1',
	attachments: [],
	author: null,
	body: 'Hi',
	created_at: new Date(2026, 11, 3, 9).toISOString(),
	edited_at: null,
	mentions: [],
	task_id: 't1'
};
const activity: ActivityResponse[] = [
	{ id: 'a1', kind: 'created', details: {}, occurred_at: new Date(2026, 11, 1, 9).toISOString() },
	{
		id: 'a2',
		kind: 'comment_added',
		details: {},
		occurred_at: new Date(2026, 11, 3, 9).toISOString()
	}
];

describe('dayLabel', () => {
	it('says Today and Yesterday', () => {
		expect(dayLabel('2026-12-04', now)).toBe('Today');
		expect(dayLabel('2026-12-03', now)).toBe('Yesterday');
		expect(dayLabel('2026-12-01', now)).toBe('Tuesday, December 1');
	});
});

describe('buildFeed', () => {
	it('groups by day and hides comment events in All', () => {
		const days = buildFeed([comment], activity, 'all', now);

		expect(days.map((day) => day.label)).toEqual(['Tuesday, December 1', 'Yesterday']);
		expect(days[1]?.entries.map((entry) => entry.id)).toEqual(['c1']);
	});

	it('filters to comments or activity', () => {
		expect(
			buildFeed([comment], activity, 'comments', now).flatMap((day) => day.entries)
		).toHaveLength(1);
		expect(
			buildFeed([comment], activity, 'activity', now).flatMap((day) => day.entries)
		).toHaveLength(2);
	});
});
