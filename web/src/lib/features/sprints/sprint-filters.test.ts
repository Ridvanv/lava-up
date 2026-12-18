import { describe, expect, it } from 'vitest';
import { makeTask } from '#lib/testing/fixtures.js';
import { matchesAssignees, matchesEpics, NO_EPIC, SORTABLE_COLUMNS } from './sprint-list';

const person = (userId: string) => ({
	user_id: userId,
	display_name: userId,
	email: `${userId}@example.test`,
	role: 'member'
});

describe('matchesAssignees', () => {
	const ada = makeTask({ assignees: [person('ada')] });
	const unassigned = makeTask({ assignees: [] });

	it('lets every task through when no one is picked', () => {
		expect(matchesAssignees(ada, [])).toBe(true);
		expect(matchesAssignees(unassigned, [])).toBe(true);
	});

	it('keeps tasks assigned to one of the picked people', () => {
		expect(matchesAssignees(ada, ['ada', 'grace'])).toBe(true);
		expect(matchesAssignees(ada, ['grace'])).toBe(false);
		expect(matchesAssignees(unassigned, ['ada'])).toBe(false);
	});

	it('keeps a parent when one of its subtasks is assigned to a picked person', () => {
		const subtask = makeTask({ assignees: [person('grace')] });

		expect(matchesAssignees(unassigned, ['grace'], [subtask])).toBe(true);
		expect(matchesAssignees(unassigned, ['ada'], [subtask])).toBe(false);
	});
});

describe('matchesEpics', () => {
	const inCheckout = makeTask({ epic_id: 'e1' });
	const loose = makeTask({ epic_id: null });

	it('keeps tasks of a picked epic, or without one when "No epic" is picked', () => {
		expect(matchesEpics(inCheckout, [])).toBe(true);
		expect(matchesEpics(inCheckout, ['e1'])).toBe(true);
		expect(matchesEpics(inCheckout, ['e2'])).toBe(false);
		expect(matchesEpics(loose, ['e1'])).toBe(false);
		expect(matchesEpics(loose, [NO_EPIC])).toBe(true);
	});
});

describe('SORTABLE_COLUMNS', () => {
	it('starts with the name and covers every hideable column', () => {
		expect(SORTABLE_COLUMNS[0]).toBe('name');
		expect(SORTABLE_COLUMNS).toContain('points');
		expect(SORTABLE_COLUMNS).not.toContain('group');
	});
});
