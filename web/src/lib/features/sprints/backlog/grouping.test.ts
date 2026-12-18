import { describe, expect, it } from 'vitest';
import type { TaskPriority } from '@lavaup/sdk/rest';
import { makeEpic, makeField, makeTask } from '#lib/testing/fixtures.js';
import { groupTasks, type GroupingContext } from './grouping';

const field = makeField({
	id: 'f1',
	name: 'Impact',
	group_id: 'l1',
	options: [
		{ id: 'o-hi', name: 'High', color: '#f00', position: 1 },
		{ id: 'o-lo', name: 'Low', color: '#0f0', position: 2 }
	]
});
const context: GroupingContext = {
	lists: [{ id: 'l1', name: 'Web', key: 'WEB', sprints: [] }],
	statuses: {},
	fields: { l1: [field] },
	epics: { l1: [makeEpic({ id: 'e1', name: 'Checkout', group_id: 'l1' })] }
};
const task = (id: string, value?: string, priority: TaskPriority | null = null) =>
	makeTask({
		id,
		group_id: 'l1',
		priority,
		fields: value === undefined ? [] : [{ field_id: 'f1', kind: 'dropdown', value }]
	});

describe('groupTasks', () => {
	it('groups by a dropdown field in option order, with a trailing "No …" group', () => {
		const groups = groupTasks(
			[task('a', 'o-lo'), task('b', 'o-hi'), task('c')],
			{ kind: 'field', name: 'Impact' },
			context
		);

		expect(groups.map((group) => [group.label, group.tasks.map((item) => item.id)])).toEqual([
			['High', ['b']],
			['Low', ['a']],
			['No Impact', ['c']]
		]);
	});

	it('groups by epic, with a trailing "No epic" group', () => {
		const groups = groupTasks(
			[makeTask({ id: 'a', group_id: 'l1', epic_id: 'e1' }), task('b')],
			{ kind: 'epic' },
			context
		);

		expect(groups.map((group) => [group.label, group.tasks.map((item) => item.id)])).toEqual([
			['Checkout', ['a']],
			['No epic', ['b']]
		]);
	});

	it('groups by priority and drops empty priorities', () => {
		const groups = groupTasks(
			[task('a', undefined, 'high'), task('b')],
			{ kind: 'priority' },
			context
		);

		expect(groups.map((group) => group.label)).toEqual(['High', 'No priority']);
	});
});
