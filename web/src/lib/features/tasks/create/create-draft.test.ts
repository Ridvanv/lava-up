import { describe, expect, it } from 'vitest';
import {
	emptyEpicDraft,
	emptyTaskDraft,
	epicRequest,
	taskRequest,
	toggleIn,
	validateEpic,
	validateTask
} from './create-draft';

describe('task drafts', () => {
	it('needs a name and dates in order', () => {
		const draft = emptyTaskDraft('list-1');

		expect(validateTask(draft)).toEqual({ title: 'Give the task a name.' });
		expect(
			validateTask({ ...draft, title: 'Ship', startDate: '2026-12-10', dueDate: '2026-12-01' })
		).toEqual({ dates: 'The due date is before the start date.' });
		expect(validateTask({ ...draft, title: 'x'.repeat(201) }).title).toMatch(/200/);
		expect(validateTask({ ...draft, listId: '', title: 'Ship' })).toEqual({ list: 'Pick a list.' });
	});

	it('builds the create request, trimming and blanking', () => {
		const draft = {
			...emptyTaskDraft('list-1', 'sprint-1'),
			title: '  Ship it ',
			description: '   ',
			priority: 'high' as const,
			points: 3
		};

		expect(taskRequest(draft)).toEqual({
			title: 'Ship it',
			description: null,
			status_id: null,
			priority: 'high',
			start_date: null,
			due_date: null,
			story_points: 3
		});
	});
});

describe('epic drafts', () => {
	it('needs a name and a target on or after the start', () => {
		const draft = emptyEpicDraft('list-1');

		expect(validateEpic(draft)).toEqual({ name: 'Give the epic a name.' });
		expect(
			validateEpic({ ...draft, name: 'Login', startDate: '2026-12-10', targetDate: '2026-12-10' })
		).toEqual({});
		expect(
			validateEpic({ ...draft, name: 'Login', startDate: '2026-12-10', targetDate: '2026-12-09' })
				.dates
		).toBeDefined();
	});

	it('builds the request with its colour', () => {
		expect(
			epicRequest({ ...emptyEpicDraft('list-1'), name: ' Login ', description: 'Why' })
		).toEqual({
			name: 'Login',
			description: 'Why',
			color: '#6366f1',
			start_date: null,
			target_date: null
		});
	});
});

it('toggles items by key', () => {
	const ana = { user_id: 'a', display_name: 'Ana' };

	expect(toggleIn([], ana, (person) => person.user_id)).toEqual([ana]);
	expect(toggleIn([ana], ana, (person) => person.user_id)).toEqual([]);
});
