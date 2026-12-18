import type {
	CreateEpicRequest,
	CreateTaskRequest,
	TagLabelResponse,
	TaskPriority
} from '@lavaup/sdk/rest';

/** What the create dialog makes. */
export type CreateKind = 'task' | 'epic';

/** A person picked in the create dialog (assignee). */
export type DraftPerson = { readonly user_id: string; readonly display_name: string };

/** ClickUp's "Create task" with details: everything a task can start with. */
export type TaskDraft = {
	listId: string;
	title: string;
	description: string;
	statusId: string | null;
	priority: TaskPriority | null;
	assignees: DraftPerson[];
	tags: TagLabelResponse[];
	startDate: string | null;
	dueDate: string | null;
	points: number | null;
	epicId: string | null;
	sprintId: string | null;
};

/** An epic is always made with details: a name, what it is for, its colour and its dates. */
export type EpicDraft = {
	listId: string;
	name: string;
	description: string;
	color: string;
	startDate: string | null;
	targetDate: string | null;
};

export type DraftErrors = Partial<Record<'title' | 'name' | 'dates' | 'list', string>>;

/** Epic colours offered in the dialog (the backend takes any `#rrggbb`). */
export const EPIC_COLORS = [
	'#6366f1',
	'#8b5cf6',
	'#ec4899',
	'#ef4444',
	'#f97316',
	'#eab308',
	'#22c55e',
	'#14b8a6',
	'#0ea5e9',
	'#64748b'
] as const;

const TITLE_LIMIT = 200;
const NAME_LIMIT = 100;

export function emptyTaskDraft(listId: string, sprintId: string | null = null): TaskDraft {
	return {
		listId,
		title: '',
		description: '',
		statusId: null,
		priority: null,
		assignees: [],
		tags: [],
		startDate: null,
		dueDate: null,
		points: null,
		epicId: null,
		sprintId
	};
}

export function emptyEpicDraft(listId: string): EpicDraft {
	return {
		listId,
		name: '',
		description: '',
		color: EPIC_COLORS[0],
		startDate: null,
		targetDate: null
	};
}

/** `end` is on or after `start` when both are set (ISO dates compare as strings). */
const datesInOrder = (start: string | null, end: string | null): boolean =>
	start === null || end === null || end >= start;

export function validateTask(draft: TaskDraft): DraftErrors {
	const errors: DraftErrors = {};
	const title = draft.title.trim();

	if (draft.listId === '') errors.list = 'Pick a list.';
	if (title === '') errors.title = 'Give the task a name.';
	else if (title.length > TITLE_LIMIT)
		errors.title = `Keep the name under ${String(TITLE_LIMIT)} characters.`;
	if (!datesInOrder(draft.startDate, draft.dueDate))
		errors.dates = 'The due date is before the start date.';

	return errors;
}

export function validateEpic(draft: EpicDraft): DraftErrors {
	const errors: DraftErrors = {};
	const name = draft.name.trim();

	if (draft.listId === '') errors.list = 'Pick a list.';
	if (name === '') errors.name = 'Give the epic a name.';
	else if (name.length > NAME_LIMIT)
		errors.name = `Keep the name under ${String(NAME_LIMIT)} characters.`;
	if (!datesInOrder(draft.startDate, draft.targetDate))
		errors.dates = 'The target date is before the start date.';

	return errors;
}

const blankToNull = (text: string): string | null => (text.trim() === '' ? null : text.trim());

/** The create call itself; assignees, tags, the epic and the sprint follow on the new task. */
export function taskRequest(draft: TaskDraft): CreateTaskRequest {
	return {
		title: draft.title.trim(),
		description: blankToNull(draft.description),
		status_id: draft.statusId,
		priority: draft.priority,
		start_date: draft.startDate,
		due_date: draft.dueDate,
		story_points: draft.points
	};
}

export function epicRequest(draft: EpicDraft): CreateEpicRequest {
	return {
		name: draft.name.trim(),
		description: blankToNull(draft.description),
		color: draft.color,
		start_date: draft.startDate,
		target_date: draft.targetDate
	};
}

/** Toggles an item in a list by id (assignees by `user_id`, tags by `id`). */
export function toggleIn<T>(items: readonly T[], item: T, key: (value: T) => string): T[] {
	return items.some((value) => key(value) === key(item))
		? items.filter((value) => key(value) !== key(item))
		: [...items, item];
}
