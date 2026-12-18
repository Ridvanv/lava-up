<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { goto, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import type { AssigneeResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import SprintHeader from '#lib/features/sprints/components/SprintHeader.svelte';
	import SprintToolbar from '#lib/features/sprints/components/SprintToolbar.svelte';
	import SprintViewTabs from '#lib/features/sprints/components/SprintViewTabs.svelte';
	import { setSprintContext } from '#lib/features/sprints/sprint-context.js';
	import { groupByStatus, todayIso } from '#lib/features/sprints/sprint-list.js';
	import { SprintTasksState } from '#lib/features/sprints/sprint-tasks.svelte.js';
	import { SprintViewState } from '#lib/features/sprints/sprint-view-state.svelte.js';
	import { viewFromRouteId } from '#lib/features/sprints/views.js';
	import { toast } from 'svelte-sonner';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { sortTasks } from '#lib/features/sprints/sprint-list.js';
	import CreateDialog from '#lib/features/tasks/create/CreateDialog.svelte';
	import type { CreateKind } from '#lib/features/tasks/create/create-draft.js';
	import { placement } from '#lib/features/tasks/drop-placement.js';
	import { RowDrag, setRowDrag, type DropTarget } from '#lib/features/tasks/row-drag.svelte.js';
	import { setTaskActions, TaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getProfileAside } from '#lib/features/people/profile-aside.svelte.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const shell = getShellState();
	const view = new SprintViewState({ hidden: ['sprint', 'status', 'list'] });
	const tasks = new SprintTasksState(
		getAppProvider(),
		untrack(() => data.sprint.group_id),
		untrack(() => data.sprint.id),
		untrack(() => data.tasks)
	);
	const today = todayIso();
	/** The detailed create dialog (a task with details, or an epic). */
	let creating = $state(false);
	let createKind = $state<CreateKind>('task');
	const actions = new TaskActions(
		getAppProvider(),
		tasks,
		untrack(() => data.sprint.id)
	);
	setTaskActions(actions);
	actions.seedSubtasks(untrack(() => data.subtasks));
	view.descendantsOf = (taskId) => actions.descendantsOf(taskId);
	$effect(() => {
		actions.scopeSprintId = data.sprint.id;
	});

	// The points column's lock: who it hides the points from, and who is looking.
	const user = getUserProvider();
	$effect(() => {
		view.pointLockTarget = {
			kind: 'sprint',
			sprintId: data.sprint.id,
			groupId: data.sprint.group_id
		};
		view.pointLock = data.sprint.point_lock ?? null;
		view.viewerId = user.me?.id ?? null;
	});

	/** Row drag and drop in the List view: reorder inside a status, or drop into another status. */
	function onDrop(taskId: string, target: DropTarget): void {
		const task = tasks.tasks.find((item) => item.id === taskId);

		if (task === undefined || target.kind === 'sprint') return;
		const ordered = sortTasks(
			tasks.tasks.filter((item) => item.status.id === target.zone && view.matches(item)),
			null
		);
		const place = placement(ordered, taskId, target);

		if (place === null) return;
		const status =
			target.zone === task.status.id
				? null
				: (data.statuses.find((item) => item.id === target.zone) ?? null);

		actions
			.move(task, place.afterId, place.beforeId, status)
			.catch((error: unknown) => toast.error(describeApiError(error, 'Could not move the task.')));
	}
	const drag = new RowDrag(onDrop);
	setRowDrag(drag);
	$effect(() => {
		drag.enabled = view.sort === null; // manual order only applies without a column sort
	});

	// Client navigation to another sprint reuses this layout: re-seed from the new `load` data.
	$effect(() => {
		const next = data;

		untrack(() => {
			tasks.hydrate(next.sprint.group_id, next.sprint.id, next.tasks);
			actions.seedSubtasks(next.subtasks);
		});
	});

	const current = $derived(viewFromRouteId(page.route.id));
	/** The sprint's tasks and all their subtasks: everyone assigned to either is in the sprint. */
	const everyTask = $derived([...tasks.tasks, ...Object.values(actions.subtasks).flat()]);
	const people = $derived<AssigneeResponse[]>([
		...new Map(
			everyTask.flatMap((task) => task.assignees).map((person) => [person.user_id, person])
		).values()
	]);

	// Filtering by a person shows the subtasks that are theirs under their parents.
	$effect(() => {
		const picked = view.assignees;

		if (picked.length === 0) return;
		untrack(() => {
			const parents = tasks.tasks
				.filter((task) =>
					actions
						.descendantsOf(task.id)
						.some((child) => child.assignees.some((person) => picked.includes(person.user_id)))
				)
				.map((task) => task.id);

			actions.expanded = [...new Set([...actions.expanded, ...parents])];
		});
	});

	/** "+ Task" in any view: the inline row lives in the List view, so go there first. */
	async function openAddTask(): Promise<void> {
		if (current !== 'list')
			await goto(resolve('/(protected)/sprints/[sprintId]', { sprintId: data.sprint.id }));
		await tick();
		const first = groupByStatus(data.statuses, tasks.tasks)[0]?.status ?? data.statuses[0];

		if (first !== undefined) view.addingIn = first.id;
	}

	setSprintContext({
		tasks,
		view,
		get sprint() {
			return data.sprint;
		},
		get statuses() {
			return data.statuses;
		},
		today,
		openAddTask: () => void openAddTask()
	});

	// The profile aside shows a person's tasks in this sprint and can filter the list to them.
	const profileAside = getProfileAside();
	$effect(() => {
		if (profileAside === null) return;
		profileAside.source = {
			label: `In ${data.sprint.name}`,
			tasks: () => everyTask,
			filter: {
				active: (userId) => view.assignees.includes(userId),
				toggle: (userId) => view.toggleAssignee(userId)
			}
		};

		return () => (profileAside.source = null);
	});

	$effect(() => {
		shell.createTask = () => void openAddTask();

		return () => (shell.createTask = null);
	});
</script>

<!-- Fills the content area: header, tabs and toolbar on top, the view takes the rest. -->
<div class="flex h-full min-h-0 flex-col">
	<div class="shrink-0">
		<SprintHeader
			sprint={data.sprint}
			location={data.location}
			notEstimated={tasks.tasks.filter((task) => task.story_points === null).length}
			favorite={shell.isFavorite(data.sprint.id)}
			onToggleFavorite={() => shell.toggleFavorite(data.sprint.id)}
			tasks={tasks.tasks}
			statuses={data.statuses}
		/>
		<div class="mt-2"><SprintViewTabs sprintId={data.sprint.id} /></div>
		<SprintToolbar
			{view}
			{people}
			statuses={data.statuses}
			tasks={tasks.tasks}
			onAddTask={() => void openAddTask()}
			onCreate={(kind: CreateKind) => {
				createKind = kind;
				creating = true;
			}}
		/>
	</div>
	<div class="flex min-h-0 flex-1 flex-col overflow-auto">
		{@render children()}
	</div>
</div>

{#if data.location !== null}
	<CreateDialog
		bind:open={creating}
		bind:kind={createKind}
		workspaceId={data.location.space.id}
		lists={[data.location.list]}
		listId={data.sprint.group_id}
		sprintId={data.sprint.id}
		onCreated={() => void refreshAll()}
	/>
{/if}
