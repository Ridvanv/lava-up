import { describe, expect, it } from 'vitest';
import type { AutomationResponse, StatusResponse } from '@lavaup/sdk/rest';
import { makeStatus } from '#lib/testing/fixtures.js';
import {
	buildAutomation,
	draftFromAutomation,
	draftFromTemplate,
	newStep,
	hasReviewMessage,
	scopedName,
	reviewStatus,
	type AutomationDraft
} from './automation-draft';

const ana = { user_id: '11111111-1111-1111-1111-111111111111', display_name: 'Ana Maria' };
const bo = { user_id: '22222222-2222-2222-2222-222222222222', display_name: 'Bo' };

const draft: AutomationDraft = {
	name: ' Close out ',
	trigger: 'status_changed',
	triggerStatusId: 's-done',
	steps: [newStep('set_priority', { priority: 'low' })]
};

const status = (id: string, name: string, category: StatusResponse['category']) =>
	makeStatus({ id, name, category });

function saved(patch: Partial<AutomationResponse>): AutomationResponse {
	return {
		id: 'a1',
		group_id: 'g1',
		name: 'Saved',
		enabled: true,
		conditions: [],
		created_at: '2026-12-01T00:00:00Z',
		updated_at: '2026-12-01T00:00:00Z',
		created_by: null,
		trigger: { kind: 'task_created' },
		actions: [],
		...patch
	};
}

describe('buildAutomation', () => {
	it('builds a status trigger and one action', () => {
		expect(buildAutomation(draft)).toEqual({
			name: 'Close out',
			trigger: { kind: 'status_changed', to: { type: 'status', status_id: 's-done' } },
			conditions: [],
			actions: [{ kind: 'set_priority', priority: 'low' }],
			enabled: true
		});
	});

	it('limits the rule to tickets of a sprint', () => {
		const request = buildAutomation({ ...draft, sprintId: 'sp5', taskIds: ['t1', 't2'] });

		expect(request?.conditions).toEqual([
			{ kind: 'sprint', in_sprint: true, sprint_id: 'sp5' },
			{ kind: 'task_in', task_ids: ['t1', 't2'] }
		]);
		const back = request === null ? null : draftFromAutomation(saved({ ...request }), []);

		expect([back?.sprintId, back?.taskIds]).toEqual(['sp5', ['t1', 't2']]);
	});

	it('keeps "once per ticket"', () => {
		const request = buildAutomation({ ...draft, oncePerTask: true });

		expect(request?.conditions).toEqual([{ kind: 'once_per_task' }]);
		expect(
			request === null ? null : draftFromAutomation(saved({ ...request }), [])?.oncePerTask
		).toBe(true);
	});

	it('limits the rule to one sprint', () => {
		const request = buildAutomation({ ...draft, sprintId: 'sp5' });

		expect(request?.conditions).toEqual([{ kind: 'sprint', in_sprint: true, sprint_id: 'sp5' }]);
		expect(request === null ? null : draftFromAutomation(saved({ ...request }), [])?.sprintId).toBe(
			'sp5'
		);
	});

	it('waits for what every step needs', () => {
		expect(
			buildAutomation({ ...draft, steps: [newStep('post_comment', { text: '  ' })] })
		).toBeNull();
		expect(buildAutomation({ ...draft, steps: [newStep('set_status')] })).toBeNull();
		expect(buildAutomation({ ...draft, steps: [newStep('add_assignee')] })).toBeNull();
		expect(buildAutomation({ ...draft, steps: [] })).toBeNull();
		expect(buildAutomation({ ...draft, name: '' })).toBeNull();
		expect(
			buildAutomation({ ...draft, steps: [newStep('create_subtask', { text: 'QA' })] })?.actions
		).toEqual([{ kind: 'create_subtask', title: 'QA' }]);
	});

	it('treats "any status" as no target', () => {
		expect(buildAutomation({ ...draft, triggerStatusId: null })?.trigger).toEqual({
			kind: 'status_changed',
			to: null
		});
	});

	it('encodes mentions and assigns the people a comment tags', () => {
		const comment = newStep('post_comment', {
			text: 'Please review @Ana Maria',
			people: [ana, bo], // Bo was picked, then deleted from the text
			assignMentioned: true
		});

		expect(buildAutomation({ ...draft, steps: [comment, newStep('notify')] })?.actions).toEqual([
			{ kind: 'post_comment', body: `Please review <@${ana.user_id}>` },
			{ kind: 'add_assignee', user_id: ana.user_id },
			{ kind: 'notify', watchers: true }
		]);
	});
});

describe('draftFromAutomation', () => {
	it('folds the assigns after a comment back into it', () => {
		const result = draftFromAutomation(
			saved({
				trigger: { kind: 'status_changed', to: { type: 'status', status_id: 's-review' } },
				actions: [
					{ kind: 'post_comment', body: `Over to you <@${ana.user_id}>` },
					{ kind: 'add_assignee', user_id: ana.user_id },
					{ kind: 'add_assignee', user_id: bo.user_id }
				]
			}),
			[ana, bo]
		);

		expect(result?.triggerStatusId).toBe('s-review');
		expect(result?.steps.map((step) => [step.action, step.text, step.assignMentioned])).toEqual([
			['post_comment', 'Over to you @Ana Maria', true],
			['add_assignee', '', false]
		]);
		expect(result?.steps[1]?.people).toEqual([bo]);
	});

	it('round-trips through buildAutomation', () => {
		const actions = [
			{ kind: 'post_comment', body: `Hi <@${bo.user_id}>` },
			{ kind: 'add_assignee', user_id: bo.user_id }
		] as const;
		const back = draftFromAutomation(saved({ actions: [...actions] }), [bo]);

		expect(back === null ? null : buildAutomation(back)?.actions).toEqual(actions);
	});

	it('gives up on what the builder cannot show', () => {
		expect(
			draftFromAutomation(saved({ conditions: [{ kind: 'subtask', is_subtask: true }] }), [])
		).toBeNull();
		expect(draftFromAutomation(saved({ trigger: { kind: 'tag_added' } }), [])).toBeNull();
		expect(
			draftFromAutomation(saved({ actions: [{ kind: 'add_tag', tag_id: 't1' }] }), [])
		).toBeNull();
	});
});

describe('templates', () => {
	const statuses = [
		status('s1', 'To do', 'not_started'),
		status('s2', 'In progress', 'active'),
		status('s3', 'In Review', 'active'),
		status('s4', 'Done', 'completed')
	];

	it('finds the review status by name, else the first active one', () => {
		expect(reviewStatus(statuses)?.id).toBe('s3');
		expect(reviewStatus(statuses.filter((item) => item.id !== 's3'))?.id).toBe('s2');
	});

	it('fills the review template but leaves the comment to write', () => {
		const filled = draftFromTemplate('review', statuses);

		expect(filled.name).toBe('Review message');
		expect(filled.triggerStatusId).toBe('s3');
		expect(filled.steps[0]?.action).toBe('post_comment');
		expect(filled.steps[0]?.assignMentioned).toBe(true);
		expect(filled.oncePerTask).toBe(true);
		expect(buildAutomation(filled)).toBeNull(); // off until the comment is set
		expect(draftFromTemplate('done-notify', statuses).triggerStatusId).toBe('s4');
	});

	it('knows when a list already has its review message', () => {
		const comment = saved({
			name: 'Ping reviewer',
			trigger: { kind: 'status_changed', to: { type: 'status', status_id: 's3' } },
			actions: [{ kind: 'post_comment', body: 'Look' }]
		});

		expect(hasReviewMessage([], statuses)).toBe(false);
		expect(hasReviewMessage([comment], statuses)).toBe(true);
		expect(hasReviewMessage([saved({ name: 'Review message' })], statuses)).toBe(true);

		const sprintFive = saved({
			name: 'Review message',
			conditions: [{ kind: 'sprint', in_sprint: true, sprint_id: 'sp5' }]
		});

		expect(hasReviewMessage([sprintFive], statuses, 'sp5')).toBe(true);
		expect(hasReviewMessage([sprintFive], statuses, 'sp6')).toBe(false);
		expect(hasReviewMessage([comment], statuses, 'sp6')).toBe(true); // list-wide covers every sprint

		const ticket = saved({
			name: 'Review message',
			conditions: [
				{ kind: 'sprint', in_sprint: true, sprint_id: 'sp5' },
				{ kind: 'task_in', task_ids: ['t1'] }
			]
		});

		expect(hasReviewMessage([ticket], statuses, 'sp5', 't1')).toBe(true);
		expect(hasReviewMessage([ticket], statuses, 'sp5', 't2')).toBe(false);
	});
});

describe('scopedName', () => {
	it('names the tickets, else the sprint, else nothing', () => {
		expect(scopedName('Review message', 'Sprint 5', ['WEB-1'])).toBe('Review message · WEB-1');
		expect(scopedName('Review message', null, ['WEB-1', 'WEB-2', 'WEB-3', 'WEB-4'])).toBe(
			'Review message · WEB-1, WEB-2 +2'
		);
		expect(scopedName('Review message', 'Sprint 5', [])).toBe('Review message · Sprint 5');
		expect(scopedName('Review message', null, [])).toBe('Review message');
	});
});
