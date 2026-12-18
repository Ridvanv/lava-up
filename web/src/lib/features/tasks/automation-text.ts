import type { Action, Condition, Trigger } from '@lavaup/sdk/rest';
import { PRIORITY_LABELS } from '#lib/components/custom/priority-icon/index.js';

/** Names for the ids an automation stores (statuses of the list, sprints). */
export interface AutomationLookup {
	readonly statuses: ReadonlyMap<string, string>;
	readonly sprints?: ReadonlyMap<string, string>;
	/** user id → display name, to name the people a comment tags or an action assigns. */
	readonly people?: ReadonlyMap<string, string>;
	/** task id → key ("WEB-12"), to name the ticket a rule is limited to. */
	readonly tasks?: ReadonlyMap<string, string>;
}

function personName(id: string, lookup: AutomationLookup): string {
	return lookup.people?.get(id) ?? 'someone';
}

/** "Ana", "Ana and Bo", "Ana, Bo and Cy". */
function joinNames(names: readonly string[]): string {
	if (names.length <= 1) return names[0] ?? '';

	return `${names.slice(0, -1).join(', ')} and ${names.at(-1) ?? ''}`;
}

const CATEGORY_LABELS = {
	not_started: 'not started',
	active: 'active',
	completed: 'done',
	cancelled: 'cancelled'
} as const;

/** "When status changes to Done", "When a task is created", … */
export function describeTrigger(trigger: Trigger, lookup: AutomationLookup): string {
	switch (trigger.kind) {
		case 'task_created':
			return 'When a task is created';
		case 'status_changed': {
			const to = trigger.to;

			if (to === null || to === undefined) return 'When the status changes';
			const name =
				to.type === 'status'
					? (lookup.statuses.get(to.status_id) ?? 'a status')
					: `any ${CATEGORY_LABELS[to.category]} status`;

			return `When status changes to ${name}`;
		}
		case 'assignee_added':
			return 'When someone is assigned';
		case 'priority_changed':
			return 'When the priority changes';
		case 'tag_added':
			return 'When a tag is added';
		case 'custom_field_changed':
			return 'When a custom field changes';
		case 'checklist_completed':
			return 'When a checklist is completed';
		case 'due_date_reached': {
			const days = trigger.offset_days ?? 0;

			if (days === 0) return 'When the due date arrives';

			return days < 0
				? `${String(-days)} day${days === -1 ? '' : 's'} before the due date`
				: `${String(days)} day${days === 1 ? '' : 's'} after the due date`;
		}
	}
}

/** "set status to Done", "post a comment", … */
export function describeAction(action: Action, lookup: AutomationLookup): string {
	switch (action.kind) {
		case 'set_status':
			return `set status to ${lookup.statuses.get(action.status_id) ?? 'a status'}`;
		case 'set_priority':
			return `set priority to ${PRIORITY_LABELS[action.priority]}`;
		case 'add_assignee':
			return `assign ${personName(action.user_id, lookup)}`;
		case 'remove_assignee':
			return `unassign ${personName(action.user_id, lookup)}`;
		case 'add_tag':
			return 'add a tag';
		case 'remove_tag':
			return 'remove a tag';
		case 'set_field':
			return 'set a custom field';
		case 'set_relative_due_date':
			return `set the due date ${String(action.days)} days after ${action.base === 'today' ? 'today' : 'the start date'}`;
		case 'move_to_sprint':
			return `move to ${lookup.sprints?.get(action.sprint_id) ?? 'a sprint'}`;
		case 'move_to_backlog':
			return 'move to the backlog';
		case 'create_subtask':
			return `create subtask “${action.title}”`;
		case 'add_checklist':
			return `add checklist “${action.name}”`;
		case 'post_comment': {
			const ids = [
				...new Set([...action.body.matchAll(/<@([0-9a-f-]{36})>/gu)].map((match) => match[1] ?? ''))
			];

			return ids.length === 0
				? 'post a comment'
				: `post a comment tagging ${joinNames(ids.map((id) => `@${personName(id, lookup)}`))}`;
		}
		case 'notify':
			return action.watchers === true ? 'notify the watchers' : 'notify people';
	}
}

/** "When status changes to Done → set priority to Low, post a comment". */
export function describeAutomation(
	automation: {
		readonly trigger: Trigger;
		readonly actions: readonly Action[];
		readonly conditions?: readonly Condition[];
	},
	lookup: AutomationLookup
): string {
	const actions = automation.actions.map((action) => describeAction(action, lookup)).join(', ');
	const sprint = (automation.conditions ?? []).find((condition) => condition.kind === 'sprint');
	const scope =
		sprint?.kind !== 'sprint'
			? ''
			: sprint.sprint_id !== null && sprint.sprint_id !== undefined
				? ` in ${lookup.sprints?.get(sprint.sprint_id) ?? 'a sprint'}`
				: sprint.in_sprint
					? ' in a sprint'
					: ' in the backlog';

	const tickets = (automation.conditions ?? []).find((condition) => condition.kind === 'task_in');
	const count = tickets?.kind === 'task_in' ? tickets.task_ids.length : 0;
	const only =
		count === 0
			? ''
			: count === 1
				? ` (${lookup.tasks?.get(tickets?.kind === 'task_in' ? (tickets.task_ids[0] ?? '') : '') ?? '1 ticket'})`
				: ` (${String(count)} tickets)`;

	const once = (automation.conditions ?? []).some((condition) => condition.kind === 'once_per_task')
		? ', once per ticket'
		: '';

	return `${describeTrigger(automation.trigger, lookup)}${scope}${only}${once} → ${actions}`;
}

/** One condition in words, for the dry-run checklist: "Status is Done", "Has a tag", … */
export function describeCondition(condition: Condition, lookup: AutomationLookup): string {
	switch (condition.kind) {
		case 'status_in': {
			const names = [
				...(condition.statuses ?? []).map((id) => lookup.statuses.get(id) ?? 'a status'),
				...(condition.categories ?? []).map((category) => CATEGORY_LABELS[category])
			];

			return `Status is ${joinNames(names) || 'any'}`;
		}
		case 'priority_in':
			return `Priority is ${joinNames(condition.priorities.map((priority) => PRIORITY_LABELS[priority]))}`;
		case 'has_tag':
			return 'Has the tag';
		case 'assignee_includes':
			return `Assigned to ${personName(condition.user_id, lookup)}`;
		case 'field':
			return 'Custom field matches';
		case 'subtask':
			return condition.is_subtask ? 'Is a subtask' : 'Is a top-level task';
		case 'sprint':
			return condition.sprint_id !== null && condition.sprint_id !== undefined
				? `In ${lookup.sprints?.get(condition.sprint_id) ?? 'the sprint'}`
				: condition.in_sprint
					? 'In a sprint'
					: 'In the backlog';
		case 'task_in':
			return `Is one of ${joinNames(condition.task_ids.map((id) => lookup.tasks?.get(id) ?? 'a ticket'))}`;
		case 'once_per_task':
			return 'Has not run on this ticket before';
	}
}
