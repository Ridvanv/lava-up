import type {
	Action,
	AutomationResponse,
	Condition,
	CreateAutomationRequest,
	StatusResponse,
	TaskPriority,
	Trigger
} from '@lavaup/sdk/rest';
import { decodeMentions, encodeMentions, type Mentionable } from './mention-text';

/** The triggers and actions the builder offers (the rest stay API-only for now). */
export const DRAFT_TRIGGERS = [
	{ kind: 'task_created', label: 'Task created' },
	{ kind: 'status_changed', label: 'Status changes' },
	{ kind: 'assignee_added', label: 'Assignee added' },
	{ kind: 'priority_changed', label: 'Priority changes' },
	{ kind: 'checklist_completed', label: 'Checklist done' },
	{ kind: 'due_date_reached', label: 'Due date arrives' }
] as const;

export const DRAFT_ACTIONS = [
	{ kind: 'post_comment', label: 'Post comment' },
	{ kind: 'add_assignee', label: 'Assign people' },
	{ kind: 'set_status', label: 'Set status' },
	{ kind: 'set_priority', label: 'Set priority' },
	{ kind: 'create_subtask', label: 'Create subtask' },
	{ kind: 'add_checklist', label: 'Add checklist' },
	{ kind: 'notify', label: 'Notify watchers' },
	{ kind: 'move_to_backlog', label: 'Move to backlog' }
] as const;

export type DraftTrigger = (typeof DRAFT_TRIGGERS)[number]['kind'];

export type DraftAction = (typeof DRAFT_ACTIONS)[number]['kind'];

/** One "Then" step of the builder. */
export interface DraftStep {
	/** Only for keyed lists in the UI. */
	readonly key: string;
	readonly action: DraftAction;
	readonly statusId: string | null;
	readonly priority: TaskPriority;
	/** Comment body (with "@Name"), subtask title or checklist name. */
	readonly text: string;
	/** People "@"-mentioned in a comment, or the people "Assign people" adds. */
	readonly people: readonly Mentionable[];
	/** On a comment: also assign the people it mentions. */
	readonly assignMentioned: boolean;
}

export interface AutomationDraft {
	readonly name: string;
	readonly trigger: DraftTrigger;
	/** "Status changes" to this status; null means any status. */
	readonly triggerStatusId: string | null;
	/** Only for tasks in this sprint (one rule per sprint, e.g. a reviewer per sprint); null = any task. */
	readonly sprintId?: string | null;
	/** Only for these tickets (a reviewer per ticket); empty = every task the rest allows. */
	readonly taskIds?: readonly string[];
	/** Run at most once on each ticket (the backend skips it after a successful run). */
	readonly oncePerTask?: boolean;
	readonly steps: readonly DraftStep[];
}

let stepCount = 0;

export function newStep(
	action: DraftAction = 'post_comment',
	patch: Partial<DraftStep> = {}
): DraftStep {
	stepCount += 1;

	return {
		key: `step-${String(stepCount)}`,
		action,
		statusId: null,
		priority: 'high',
		text: '',
		people: [],
		assignMentioned: false,
		...patch
	};
}

function trigger(draft: AutomationDraft): Trigger {
	switch (draft.trigger) {
		case 'status_changed':
			return {
				kind: 'status_changed',
				to:
					draft.triggerStatusId === null
						? null
						: { type: 'status', status_id: draft.triggerStatusId }
			};
		case 'due_date_reached':
			return { kind: 'due_date_reached', offset_days: 0 };
		default:
			return { kind: draft.trigger };
	}
}

/** People whose "@Name" is still in the text (a mention can be typed and then deleted). */
export function mentionedIn(step: DraftStep): Mentionable[] {
	return step.people.filter((person) => step.text.includes(`@${person.display_name}`));
}

function stepActions(step: DraftStep): Action[] | null {
	const text = step.text.trim();

	switch (step.action) {
		case 'set_status':
			return step.statusId === null ? null : [{ kind: 'set_status', status_id: step.statusId }];
		case 'set_priority':
			return [{ kind: 'set_priority', priority: step.priority }];
		case 'post_comment': {
			if (text === '') return null;
			const mentioned = mentionedIn(step);
			const comment: Action = { kind: 'post_comment', body: encodeMentions(text, mentioned) };
			const assign = step.assignMentioned
				? mentioned.map((person): Action => ({ kind: 'add_assignee', user_id: person.user_id }))
				: [];

			return [comment, ...assign];
		}
		case 'add_assignee':
			return step.people.length === 0
				? null
				: step.people.map((person) => ({ kind: 'add_assignee', user_id: person.user_id }));
		case 'create_subtask':
			return text === '' ? null : [{ kind: 'create_subtask', title: text }];
		case 'add_checklist':
			return text === '' ? null : [{ kind: 'add_checklist', name: text }];
		case 'notify':
			return [{ kind: 'notify', watchers: true }];
		case 'move_to_backlog':
			return [{ kind: 'move_to_backlog' }];
	}
}

function conditions(draft: AutomationDraft): Condition[] {
	const sprintId = draft.sprintId ?? null;
	const taskIds = draft.taskIds ?? [];

	return [
		...(sprintId === null
			? []
			: [{ kind: 'sprint', in_sprint: true, sprint_id: sprintId } satisfies Condition]),
		...(taskIds.length === 0
			? []
			: [{ kind: 'task_in', task_ids: [...taskIds] } satisfies Condition]),
		...(draft.oncePerTask === true ? [{ kind: 'once_per_task' } satisfies Condition] : [])
	];
}

/** The sprint and tickets a saved rule is limited to, or null if it has other conditions. */
function draftScope(
	list: readonly Condition[]
): { sprintId: string | null; taskIds: string[]; oncePerTask: boolean } | null {
	let sprintId: string | null = null;
	let taskIds: string[] = [];
	let oncePerTask = false;

	for (const condition of list) {
		if (condition.kind === 'once_per_task') oncePerTask = true;
		else if (condition.kind === 'sprint' && condition.in_sprint && sprintId === null)
			sprintId = condition.sprint_id ?? null;
		else if (condition.kind === 'task_in' && taskIds.length === 0) taskIds = condition.task_ids;
		else return null;
		if (condition.kind === 'sprint' && sprintId === null) return null; // "in any sprint" only
	}

	return { sprintId, taskIds, oncePerTask };
}

/** Whether a step has everything it needs. */
export function stepReady(step: DraftStep): boolean {
	return stepActions(step) !== null;
}

/** The request for a finished draft, or null while something it needs is missing. */
export function buildAutomation(draft: AutomationDraft): CreateAutomationRequest | null {
	const name = draft.name.trim();
	const steps = draft.steps.map(stepActions);

	if (name === '' || steps.length === 0) return null;
	const actions: Action[] = [];

	for (const step of steps) {
		if (step === null) return null;
		actions.push(...step);
	}

	return { name, trigger: trigger(draft), conditions: conditions(draft), actions, enabled: true };
}

function draftTrigger(value: Trigger): Pick<AutomationDraft, 'trigger' | 'triggerStatusId'> | null {
	switch (value.kind) {
		case 'status_changed': {
			const to = value.to ?? null;

			if (value.from !== null && value.from !== undefined) return null;
			if (to === null) return { trigger: 'status_changed', triggerStatusId: null };

			return to.type === 'status'
				? { trigger: 'status_changed', triggerStatusId: to.status_id }
				: null;
		}
		case 'due_date_reached':
			return (value.offset_days ?? 0) === 0
				? { trigger: 'due_date_reached', triggerStatusId: null }
				: null;
		case 'task_created':
		case 'assignee_added':
		case 'priority_changed':
		case 'checklist_completed':
			return { trigger: value.kind, triggerStatusId: null };
		default:
			return null;
	}
}

function draftStep(action: Action, members: readonly Mentionable[]): DraftStep | null {
	const person = (id: string): Mentionable => ({
		user_id: id,
		display_name: members.find((member) => member.user_id === id)?.display_name ?? 'Someone'
	});

	switch (action.kind) {
		case 'set_status':
			return newStep('set_status', { statusId: action.status_id });
		case 'set_priority':
			return newStep('set_priority', { priority: action.priority });
		case 'post_comment': {
			const people = [...action.body.matchAll(/<@([0-9a-f-]{36})>/gu)].map((match) =>
				person(match[1] ?? '')
			);

			return newStep('post_comment', { text: decodeMentions(action.body, people), people });
		}
		case 'add_assignee':
			return newStep('add_assignee', { people: [person(action.user_id)] });
		case 'create_subtask':
			return newStep('create_subtask', { text: action.title });
		case 'add_checklist':
			return newStep('add_checklist', { text: action.name });
		case 'notify':
			return action.watchers === true && (action.users ?? []).length === 0
				? newStep('notify')
				: null;
		case 'move_to_backlog':
			return newStep('move_to_backlog');
		default:
			return null;
	}
}

/**
 * The builder's draft for a saved automation, or null when it uses something the builder
 * cannot show (conditions, other triggers or actions): then it stays API-only.
 * "Assign" actions right after a comment that mentions exactly those people fold back into
 * the comment's "also assign" box; other assigns become one "Assign people" step.
 */
export function draftFromAutomation(
	automation: AutomationResponse,
	members: readonly Mentionable[]
): AutomationDraft | null {
	const head = draftTrigger(automation.trigger);
	const scope = draftScope(automation.conditions);

	if (head === null || scope === null) return null;
	const steps: DraftStep[] = [];

	for (const action of automation.actions) {
		const step = draftStep(action, members);

		if (step === null) return null;
		const last = steps.at(-1);

		if (step.action === 'add_assignee' && last !== undefined) {
			const mentioned = last.action === 'post_comment' ? mentionedIn(last) : [];
			const id = step.people[0]?.user_id;
			const folds = mentioned.some((person) => person.user_id === id);

			if (folds) {
				steps[steps.length - 1] = { ...last, assignMentioned: true };
				continue;
			}
			if (last.action === 'add_assignee') {
				steps[steps.length - 1] = { ...last, people: [...last.people, ...step.people] };
				continue;
			}
		}
		steps.push(step);
	}

	return { name: automation.name, ...head, ...scope, steps };
}

/** Ready-made automations (ClickUp's Templates tab); each opens the builder filled in. */
export const AUTOMATION_TEMPLATES = [
	{
		id: 'review',
		title: 'Review message',
		description:
			'When a task moves to review, post your comment that tags the reviewer, and assign them.'
	},
	{
		id: 'done-notify',
		title: 'Tell watchers it is done',
		description: 'When a task is completed, notify everyone watching it.'
	},
	{
		id: 'due-urgent',
		title: 'Escalate on the due date',
		description: 'When the due date arrives, set the priority to Urgent.'
	},
	{
		id: 'new-checklist',
		title: 'Definition of done',
		description: 'When a task is created, add a "Definition of done" checklist.'
	}
] as const;

export type TemplateId = (typeof AUTOMATION_TEMPLATES)[number]['id'];

export function isTemplateId(value: string | null): value is TemplateId {
	return AUTOMATION_TEMPLATES.some((template) => template.id === value);
}

/** The list's "review" status: the first whose name says review, else the first active one. */
export function reviewStatus(statuses: readonly StatusResponse[]): StatusResponse | null {
	return (
		statuses.find((status) => /review/iu.test(status.name)) ??
		statuses.find((status) => status.category === 'active') ??
		null
	);
}

/** The standard automation every list offers. */
export const REVIEW_MESSAGE = 'Review message';

/**
 * Whether a list already has its "Review message": a rule with that name, or any rule that comments
 * when a task moves to the list's review status. With `sprintId` / `taskId`, only rules that run in
 * that sprint / for that ticket count, so each sprint or ticket can get its own reviewer.
 */
export function hasReviewMessage(
	automations: readonly AutomationResponse[],
	statuses: readonly StatusResponse[],
	sprintId: string | null = null,
	taskId: string | null = null
): boolean {
	const review = reviewStatus(statuses)?.id;
	const runsIn = (automation: AutomationResponse) =>
		automation.conditions.every((condition) => {
			if (condition.kind === 'sprint')
				return (
					sprintId === null ||
					(condition.in_sprint && (condition.sprint_id ?? sprintId) === sprintId)
				);
			if (condition.kind === 'task_in')
				return taskId === null || condition.task_ids.includes(taskId);

			return true;
		});

	return automations.some(
		(automation) =>
			runsIn(automation) &&
			(automation.name === REVIEW_MESSAGE ||
				(automation.trigger.kind === 'status_changed' &&
					automation.trigger.to?.type === 'status' &&
					automation.trigger.to.status_id === review &&
					automation.actions.some((action) => action.kind === 'post_comment')))
	);
}

export function draftFromTemplate(
	id: TemplateId,
	statuses: readonly StatusResponse[]
): AutomationDraft {
	switch (id) {
		case 'review':
			return {
				name: REVIEW_MESSAGE,
				trigger: 'status_changed',
				triggerStatusId: reviewStatus(statuses)?.id ?? null,
				// The comment is left for the user to write: the standard automation stays off until then.
				// A ticket that goes back to review is not asked again.
				oncePerTask: true,
				steps: [newStep('post_comment', { assignMentioned: true })]
			};
		case 'done-notify':
			return {
				name: 'Tell watchers it is done',
				trigger: 'status_changed',
				triggerStatusId: statuses.find((status) => status.category === 'completed')?.id ?? null,
				steps: [newStep('notify')]
			};
		case 'due-urgent':
			return {
				name: 'Escalate on the due date',
				trigger: 'due_date_reached',
				triggerStatusId: null,
				steps: [newStep('set_priority', { priority: 'urgent' })]
			};
		case 'new-checklist':
			return {
				name: 'Definition of done',
				trigger: 'task_created',
				triggerStatusId: null,
				steps: [newStep('add_checklist', { text: 'Definition of done' })]
			};
	}
}

export function emptyDraft(): AutomationDraft {
	return { name: '', trigger: 'status_changed', triggerStatusId: null, steps: [newStep()] };
}

/**
 * A rule's name with its scope, since names are unique per list: "Review message · WEB-12",
 * "Review message · WEB-12, WEB-14 +1", "Review message · Sprint 5", or just the base name.
 */
export function scopedName(
	base: string,
	sprintName: string | null,
	ticketKeys: readonly string[]
): string {
	if (ticketKeys.length > 0) {
		const more = ticketKeys.length > 2 ? ` +${String(ticketKeys.length - 2)}` : '';

		return `${base} · ${ticketKeys.slice(0, 2).join(', ')}${more}`;
	}

	return sprintName === null ? base : `${base} · ${sprintName}`;
}
