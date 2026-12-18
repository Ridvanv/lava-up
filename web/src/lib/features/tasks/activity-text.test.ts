import { describe, expect, it } from 'vitest';
import type { ActivityResponse } from '@lavaup/sdk/rest';
import { describeActivity, type ActivityLookup } from './activity-text';

const lookup: ActivityLookup = {
	statuses: new Map([
		['s1', { label: 'To Do', color: '#888' }],
		['s2', { label: 'In Review', color: '#a0f' }]
	]),
	people: new Map([['u2', 'Pieter Iepsma']]),
	tags: new Map([['t1', { label: 'frontend', color: '#0af' }]]),
	sprints: new Map([
		['sp1', 'Sprint 4'],
		['sp2', 'Sprint 5']
	]),
	epics: new Map([['e1', { label: 'Checkout', color: '#f60' }]])
};

function event(overrides: Partial<ActivityResponse>): ActivityResponse {
	return {
		id: 'a1',
		kind: 'created',
		details: {},
		occurred_at: '2026-12-01T10:00:00Z',
		actor: { user_id: 'u1', display_name: 'Ana' },
		...overrides
	};
}

describe('describeActivity', () => {
	it('names sprints a task moves between', () => {
		const sprint = (from: string | null, to: string | null) =>
			describeActivity(event({ kind: 'sprint_changed', details: { from, to } }), lookup);

		expect(sprint(null, 'sp1')).toEqual([
			'added this task to ',
			{ label: 'Sprint 4', color: null }
		]);
		expect(sprint('sp1', 'sp2')).toEqual([
			'moved this task from ',
			{ label: 'Sprint 4', color: null },
			' to ',
			{ label: 'Sprint 5', color: null }
		]);
		expect(sprint('sp2', null)).toEqual([
			'removed this task from ',
			{ label: 'Sprint 5', color: null }
		]);
	});

	it('names the epic in its colour', () => {
		expect(
			describeActivity(event({ kind: 'epic_changed', details: { from: null, to: 'e1' } }), lookup)
		).toEqual(['set epic to ', { label: 'Checkout', color: '#f60' }]);
	});

	it('names both statuses with their colours', () => {
		expect(
			describeActivity(event({ kind: 'status_changed', details: { from: 's1', to: 's2' } }), lookup)
		).toEqual([
			'changed status from ',
			{ label: 'To Do', color: '#888' },
			' to ',
			{ label: 'In Review', color: '#a0f' }
		]);
	});

	it('names the assignee, or says themselves', () => {
		expect(
			describeActivity(event({ kind: 'assignee_added', details: { user_id: 'u2' } }), lookup)
		).toEqual(['assigned this task to ', { label: 'Pieter Iepsma', color: null }]);
		expect(
			describeActivity(event({ kind: 'assignee_added', details: { user_id: 'u1' } }), lookup)
		).toEqual(['assigned this task to themselves']);
	});

	it('reads points, priority and tags', () => {
		expect(
			describeActivity(event({ kind: 'story_points_changed', details: { from: 3, to: 5 } }), lookup)
		).toEqual([
			'changed sprint points from ',
			{ label: '3', color: null },
			' to ',
			{ label: '5', color: null }
		]);
		expect(
			describeActivity(
				event({ kind: 'priority_changed', details: { from: null, to: 'high' } }),
				lookup
			)
		).toEqual(['set priority to ', { label: 'High', color: null }]);
		expect(
			describeActivity(event({ kind: 'tag_removed', details: { tag_id: 't1' } }), lookup)
		).toEqual(['removed tag ', { label: 'frontend', color: '#0af' }]);
	});

	it('names the custom field', () => {
		const withFields = { ...lookup, fields: new Map([['f1', 'Spec']]) };

		expect(
			describeActivity(event({ kind: 'field_changed', details: { field_id: 'f1' } }), withFields)
		).toEqual(['changed ', { label: 'Spec', color: null }]);
	});

	it('falls back to plain text', () => {
		expect(describeActivity(event({ kind: 'archived' }), lookup)).toEqual(['archived this task']);
	});
});
