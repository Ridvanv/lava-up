import type {
	EpicResponse,
	FieldResponse,
	StatusResponse,
	TaskPriority,
	TaskResponse
} from '@lavaup/sdk/rest';
import type { ListNode } from '../space-tree';

/** "Group by" for the backlog (ClickUp groups its backlog by any field, e.g. "Backlog status"). */
export type GroupBy =
	| { readonly kind: 'list' }
	| { readonly kind: 'status' }
	| { readonly kind: 'priority' }
	| { readonly kind: 'assignee' }
	| { readonly kind: 'epic' }
	| { readonly kind: 'field'; readonly name: string }; // a dropdown custom field, matched by name across lists

export type TaskGroup = {
	readonly id: string;
	readonly label: string;
	readonly color: string; // CSS colour for the pill
	readonly tasks: readonly TaskResponse[];
};

export type GroupingContext = {
	readonly lists: readonly ListNode[];
	readonly statuses: Readonly<Record<string, readonly StatusResponse[]>>; // per list id
	readonly fields: Readonly<Record<string, readonly FieldResponse[]>>; // dropdown fields per list id
	readonly epics: Readonly<Record<string, readonly EpicResponse[]>>; // open epics per list id
};

const NONE_COLOR = 'var(--color-ink3)';
const PRIORITIES: readonly { id: TaskPriority | 'none'; label: string; color: string }[] = [
	{ id: 'urgent', label: 'Urgent', color: 'var(--color-bad)' },
	{ id: 'high', label: 'High', color: 'var(--color-warn)' },
	{ id: 'normal', label: 'Normal', color: 'var(--color-info)' },
	{ id: 'low', label: 'Low', color: 'var(--color-ink3)' },
	{ id: 'none', label: 'No priority', color: NONE_COLOR }
];
const LIST_COLORS = [
	'var(--color-lava)',
	'var(--color-ok)',
	'var(--color-warn)',
	'var(--color-info)',
	'var(--color-bad)'
];

/** The option a task has for a dropdown field (by field name), as {name, color}. */
export function fieldOption(
	task: TaskResponse,
	name: string,
	context: GroupingContext
): { name: string; color: string } | null {
	const field = (context.fields[task.group_id] ?? []).find((item) => item.name === name);
	const value =
		field === undefined ? undefined : task.fields.find((item) => item.field_id === field.id)?.value;
	const option =
		typeof value === 'string' ? field?.options.find((item) => item.id === value) : undefined;

	return option === undefined ? null : { name: option.name, color: option.color };
}

/** Dropdown field names available for grouping (union over the space's lists). */
export function groupableFields(context: GroupingContext): string[] {
	return [
		...new Set(
			Object.values(context.fields)
				.flat()
				.filter((field) => field.kind === 'dropdown')
				.map((field) => field.name)
		)
	].sort();
}

/** Splits tasks into ordered groups; empty groups are kept for list/status/field so they take drops. */
export function groupTasks(
	tasks: readonly TaskResponse[],
	by: GroupBy,
	context: GroupingContext
): TaskGroup[] {
	switch (by.kind) {
		case 'list':
			return context.lists.map((list, index) => ({
				id: list.id,
				label: list.name,
				color: LIST_COLORS[index % LIST_COLORS.length] ?? NONE_COLOR,
				tasks: tasks.filter((task) => task.group_id === list.id)
			}));
		case 'status': {
			const statuses = Object.values(context.statuses)
				.flat()
				.filter((status) => status.archived_at === null);
			const names = [
				...new Map(
					statuses
						.sort((left, right) => left.position - right.position)
						.map((status) => [status.name, status])
				).values()
			];

			return names.map((status) => ({
				id: `status:${status.name}`,
				label: status.name,
				color: status.color,
				tasks: tasks.filter((task) => task.status.name === status.name)
			}));
		}
		case 'priority':
			return PRIORITIES.map((item) => ({
				id: `priority:${item.id}`,
				label: item.label,
				color: item.color,
				tasks: tasks.filter((task) => (task.priority ?? 'none') === item.id)
			})).filter((group) => group.tasks.length > 0);
		case 'assignee': {
			const people = new Map(
				tasks
					.flatMap((task) => task.assignees)
					.map((person) => [person.user_id, person.display_name])
			);
			const groups = [...people]
				.sort(([, leftName], [, rightName]) => leftName.localeCompare(rightName))
				.map(([id, name]) => ({
					id: `assignee:${id}`,
					label: name,
					color: 'var(--color-lava2)',
					tasks: tasks.filter((task) => task.assignees.some((person) => person.user_id === id))
				}));
			const unassigned = tasks.filter((task) => task.assignees.length === 0);

			return unassigned.length > 0
				? [
						...groups,
						{ id: 'assignee:none', label: 'Unassigned', color: NONE_COLOR, tasks: unassigned }
					]
				: groups;
		}
		case 'epic': {
			const epics = Object.values(context.epics).flat();
			const groups = epics
				.map((epic) => ({
					id: `epic:${epic.id}`,
					label: epic.name,
					color: epic.color,
					tasks: tasks.filter((task) => task.epic_id === epic.id)
				}))
				.filter((group) => group.tasks.length > 0); // a space has many epics; show those in use
			const known = new Set(epics.map((epic) => epic.id));
			const none = tasks.filter((task) => task.epic_id === null || !known.has(task.epic_id));

			return [...groups, { id: 'epic:none', label: 'No epic', color: NONE_COLOR, tasks: none }];
		}
		case 'field': {
			const options = new Map<string, string>();

			for (const field of Object.values(context.fields).flat()) {
				if (field.name !== by.name) continue;
				for (const option of [...field.options].sort(
					(left, right) => left.position - right.position
				))
					if (!options.has(option.name)) options.set(option.name, option.color);
			}
			const groups = [...options].map(([name, color]) => ({
				id: `field:${name}`,
				label: name,
				color,
				tasks: tasks.filter((task) => fieldOption(task, by.name, context)?.name === name)
			}));
			const empty = tasks.filter((task) => fieldOption(task, by.name, context) === null);

			return [
				...groups,
				{ id: 'field:none', label: `No ${by.name}`, color: NONE_COLOR, tasks: empty }
			];
		}
	}
}

export function groupByLabel(by: GroupBy): string {
	return by.kind === 'field'
		? by.name
		: { list: 'List', status: 'Status', priority: 'Priority', assignee: 'Assignee', epic: 'Epic' }[
				by.kind
			];
}
