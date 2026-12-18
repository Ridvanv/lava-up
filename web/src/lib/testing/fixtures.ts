import type { EpicResponse, FieldResponse, StatusResponse, TaskResponse } from '@lavaup/sdk/rest';

// Complete, typed API objects for unit tests: override only what a test cares about, no casts.

const STAMP = '2026-11-28T12:00:00Z';

export function makeTask(overrides: Partial<TaskResponse> = {}): TaskResponse {
	return {
		archived_at: null,
		assignees: [],
		attachment_count: 0,
		checklist: { done: 0, total: 0 },
		created_at: STAMP,
		created_by: null,
		depth: 0,
		description: null,
		due_date: null,
		epic_id: null,
		fields: [],
		group_id: 'list-1',
		id: crypto.randomUUID(),
		is_linked: false,
		key: 'T-1',
		kind: 'task',
		linked_group_ids: [],
		number: 1,
		parent_task_id: null,
		position: 0,
		priority: null,
		sprint_id: null,
		start_date: null,
		status: { id: 'todo', name: 'To Do', color: '#6b7280', category: 'not_started' },
		story_points: null,
		subtask_count: 0,
		subtask_points: 0,
		tags: [],
		title: 'Task',
		updated_at: STAMP,
		workspace_id: 'space-1',
		...overrides
	};
}

export function makeStatus(overrides: Partial<StatusResponse> = {}): StatusResponse {
	return {
		archived_at: null,
		requires_note: false,
		category: 'not_started',
		color: '#6b7280',
		created_at: STAMP,
		group_id: 'list-1',
		id: 'todo',
		is_default: false,
		name: 'To Do',
		position: 1,
		updated_at: STAMP,
		...overrides
	};
}

export function makeField(overrides: Partial<FieldResponse> = {}): FieldResponse {
	return {
		archived_at: null,
		created_at: STAMP,
		group_id: 'list-1',
		id: 'field-1',
		kind: 'dropdown',
		name: 'Field',
		options: [],
		position: 1,
		updated_at: STAMP,
		visibility: 'all',
		...overrides
	};
}

const NO_COUNTS = { active: 0, cancelled: 0, completed: 0, not_started: 0, percent: 0 };

export function makeEpic(overrides: Partial<EpicResponse> = {}): EpicResponse {
	return {
		archived_at: null,
		color: '#f60',
		created_at: STAMP,
		created_by: null,
		description: null,
		group_id: 'list-1',
		id: 'epic-1',
		name: 'Epic',
		progress: { points: NO_COUNTS, tasks: NO_COUNTS },
		start_date: null,
		target_date: null,
		updated_at: STAMP,
		...overrides
	};
}
