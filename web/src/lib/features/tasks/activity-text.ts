import type { ActivityKind, ActivityResponse } from '@lavaup/sdk/rest';
import { PRIORITY_LABELS } from '#lib/components/custom/priority-icon/index.js';
import { formatDay } from '#lib/features/sprints/sprint-list.js';

/** A highlighted value in an activity line: a status or tag shows its colour. */
export interface ActivityToken {
	readonly label: string;
	readonly color: string | null;
}

export type ActivitySegment = string | ActivityToken;

/** Names for the ids the backend stores in activity details. */
export interface ActivityLookup {
	readonly statuses: ReadonlyMap<string, ActivityToken>;
	readonly people: ReadonlyMap<string, string>;
	readonly tags: ReadonlyMap<string, ActivityToken>;
	/** Custom field names by id. */
	readonly fields?: ReadonlyMap<string, string>;
	/** Sprint names by id. */
	readonly sprints?: ReadonlyMap<string, string>;
	/** Epics by id, in their colour. */
	readonly epics?: ReadonlyMap<string, ActivityToken>;
}

const PLAIN: Partial<Record<ActivityKind, string>> = {
	created: 'created this task',
	due_date_reached: 'Due date reached',
	parent_changed: 'changed the parent task',
	archived: 'archived this task',
	restored: 'restored this task',
	checklist_item_completed: 'completed a checklist item',
	checklist_item_reopened: 'reopened a checklist item',
	field_changed: 'changed a custom field',
	sprint_changed: 'changed the sprint',
	epic_changed: 'changed the epic',
	description_changed: 'updated the description',
	comment_added: 'commented',
	comment_edited: 'edited a comment',
	comment_deleted: 'deleted a comment',
	link_added: 'linked a task',
	link_removed: 'removed a task link',
	attachment_added: 'added an attachment',
	attachment_removed: 'removed an attachment',
	branch_linked: 'linked a branch',
	branch_unlinked: 'unlinked a branch',
	git_hub_commit_linked: 'linked a commit',
	git_hub_pr_linked: 'linked a pull request'
};

const text = (value: unknown): string | null => (typeof value === 'string' ? value : null);
const token = (label: string, color: string | null = null): ActivityToken => ({ label, color });

function priority(value: unknown): string | null {
	const key = text(value);

	if (key === 'urgent' || key === 'high' || key === 'normal' || key === 'low')
		return PRIORITY_LABELS[key];

	return null;
}

/** "changed X from A to B", "set X to B" or "removed X", for a value that may be empty on either side. */
function change(name: string, from: string | null, to: string | null): ActivitySegment[] {
	if (to === null) return from === null ? [`changed ${name}`] : [`removed ${name} `, token(from)];
	if (from === null) return [`set ${name} to `, token(to)];

	return [`changed ${name} from `, token(from), ' to ', token(to)];
}

/** One activity entry as text with highlighted values, ClickUp style ("changed status from ● To Do to ● Done"). */
export function describeActivity(
	event: ActivityResponse,
	lookup: ActivityLookup
): ActivitySegment[] {
	const { details } = event;
	const from = details['from'];
	const to = details['to'];
	const person = (id: unknown) => lookup.people.get(text(id) ?? '') ?? 'someone';

	switch (event.kind) {
		case 'status_changed': {
			const status = (id: unknown) => lookup.statuses.get(text(id) ?? '') ?? token('a status');

			return ['changed status from ', status(from), ' to ', status(to)];
		}
		case 'assignee_added':
			return text(details['user_id']) === event.actor?.user_id
				? ['assigned this task to themselves']
				: ['assigned this task to ', token(person(details['user_id']))];
		case 'assignee_removed':
			return ['unassigned ', token(person(details['user_id']))];
		case 'tag_added':
		case 'tag_removed': {
			const tag = lookup.tags.get(text(details['tag_id']) ?? '') ?? token('a tag');

			return [event.kind === 'tag_added' ? 'added tag ' : 'removed tag ', tag];
		}
		case 'priority_changed':
			return change('priority', priority(from), priority(to));
		case 'start_date_changed':
		case 'due_date_changed': {
			const day = (value: unknown) => {
				const date = text(value);

				return date === null ? null : formatDay(date);
			};

			return change(
				event.kind === 'due_date_changed' ? 'due date' : 'start date',
				day(from),
				day(to)
			);
		}
		case 'story_points_changed': {
			const points = (value: unknown) => (typeof value === 'number' ? String(value) : null);

			return change('sprint points', points(from), points(to));
		}
		case 'field_changed': {
			const name = lookup.fields?.get(text(details['field_id']) ?? '');

			return name === undefined ? ['changed a custom field'] : ['changed ', token(name)];
		}
		case 'sprint_changed': {
			const sprint = (id: unknown) => {
				const key = text(id);

				return key === null ? null : token(lookup.sprints?.get(key) ?? 'a sprint');
			};
			const [left, right] = [sprint(from), sprint(to)];

			if (right === null)
				return left === null ? ['changed the sprint'] : ['removed this task from ', left];
			if (left === null) return ['added this task to ', right];

			return ['moved this task from ', left, ' to ', right];
		}
		case 'epic_changed': {
			const epic = (id: unknown) => {
				const key = text(id);

				return key === null ? null : (lookup.epics?.get(key) ?? token('an epic'));
			};
			const [left, right] = [epic(from), epic(to)];

			if (right === null) return left === null ? ['changed the epic'] : ['removed epic ', left];
			if (left === null) return ['set epic to ', right];

			return ['changed epic from ', left, ' to ', right];
		}
		case 'title_changed':
			return ['renamed this task to ', token(text(to) ?? '')];
		default:
			return [PLAIN[event.kind] ?? event.kind.replaceAll('_', ' ')];
	}
}

/** Comment kinds are left out of the "All" feed: the comment itself is there. */
export function isCommentEvent(kind: ActivityKind): boolean {
	return kind === 'comment_added' || kind === 'comment_edited' || kind === 'comment_deleted';
}
