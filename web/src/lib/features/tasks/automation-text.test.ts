import { describe, expect, it } from 'vitest';
import type { Action, Condition, Trigger } from '@lavaup/sdk/rest';
import { describeAutomation, describeTrigger } from './automation-text';

const lookup = { statuses: new Map([['s-done', 'Done']]), sprints: new Map([['sp1', 'Sprint 5']]) };

describe('describeTrigger', () => {
	it('names the status or category a status trigger waits for', () => {
		expect(
			describeTrigger(
				{ kind: 'status_changed', to: { type: 'status', status_id: 's-done' } },
				lookup
			)
		).toBe('When status changes to Done');
		expect(
			describeTrigger(
				{ kind: 'status_changed', to: { type: 'category', category: 'completed' } },
				lookup
			)
		).toBe('When status changes to any done status');
	});

	it('words due date offsets', () => {
		expect(describeTrigger({ kind: 'due_date_reached', offset_days: -2 }, lookup)).toBe(
			'2 days before the due date'
		);
		expect(describeTrigger({ kind: 'due_date_reached' }, lookup)).toBe('When the due date arrives');
	});
});

describe('describeAutomation', () => {
	it('joins the trigger and every action', () => {
		expect(
			describeAutomation(
				{
					trigger: { kind: 'task_created' },
					actions: [
						{ kind: 'set_priority', priority: 'high' },
						{ kind: 'move_to_sprint', sprint_id: 'sp1' },
						{ kind: 'notify', watchers: true }
					]
				},
				lookup
			)
		).toBe('When a task is created → set priority to High, move to Sprint 5, notify the watchers');
	});

	it('names the people a comment tags and an action assigns', () => {
		const ana = '11111111-1111-1111-1111-111111111111';
		const bo = '22222222-2222-2222-2222-222222222222';
		const people = new Map([
			[ana, 'Ana'],
			[bo, 'Bo']
		]);

		expect(
			describeAutomation(
				{
					trigger: { kind: 'status_changed', to: { type: 'status', status_id: 's-done' } },
					actions: [
						{ kind: 'post_comment', body: `<@${ana}> and <@${bo}>, have a look` },
						{ kind: 'add_assignee', user_id: ana }
					]
				},
				{ ...lookup, people }
			)
		).toBe('When status changes to Done → post a comment tagging @Ana and @Bo, assign Ana');
	});

	it('says which sprint a rule is limited to', () => {
		expect(
			describeAutomation(
				{
					trigger: { kind: 'task_created' },
					conditions: [{ kind: 'sprint', in_sprint: true, sprint_id: 'sp1' }],
					actions: [{ kind: 'notify', watchers: true }]
				},
				lookup
			)
		).toBe('When a task is created in Sprint 5 → notify the watchers');
	});

	it('names the ticket a rule is limited to', () => {
		const rule: { trigger: Trigger; conditions: Condition[]; actions: Action[] } = {
			trigger: { kind: 'task_created' },
			conditions: [{ kind: 'task_in', task_ids: ['t1'] }],
			actions: [{ kind: 'notify', watchers: true }]
		};

		expect(describeAutomation(rule, { ...lookup, tasks: new Map([['t1', 'WEB-12']]) })).toBe(
			'When a task is created (WEB-12) → notify the watchers'
		);
		expect(describeAutomation(rule, lookup)).toBe(
			'When a task is created (1 ticket) → notify the watchers'
		);
	});
});
