<script lang="ts">
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ListIcon from '@lucide/svelte/icons/list';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Share2Icon from '@lucide/svelte/icons/share-2';
	import StarIcon from '@lucide/svelte/icons/star';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import { untrack } from 'svelte';
	import { refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import { toast } from 'svelte-sonner';
	import type { AssigneeResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import BacklogTable from '#lib/features/sprints/backlog/BacklogTable.svelte';
	import BacklogToolbar from '#lib/features/sprints/backlog/BacklogToolbar.svelte';
	import ChooseListDialog from '#lib/features/sprints/backlog/ChooseListDialog.svelte';
	import { BacklogState } from '#lib/features/sprints/backlog/backlog-state.svelte.js';
	import {
		groupableFields,
		groupTasks,
		type GroupBy,
		type GroupingContext
	} from '#lib/features/sprints/backlog/grouping.js';
	import { automationsHref } from '#lib/features/automations/automation-links.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { sortTasks, sumPoints, todayIso } from '#lib/features/sprints/sprint-list.js';
	import { SprintViewState } from '#lib/features/sprints/sprint-view-state.svelte.js';
	import BulkActionBar from '#lib/features/tasks/components/bulk/BulkActionBar.svelte';
	import CreateDialog from '#lib/features/tasks/create/CreateDialog.svelte';
	import type { CreateKind } from '#lib/features/tasks/create/create-draft.js';
	import { placement } from '#lib/features/tasks/drop-placement.js';
	import { RowDrag, setRowDrag, type DropTarget } from '#lib/features/tasks/row-drag.svelte.js';
	import { setTaskActions, TaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import type { PageProps } from './$types';

	// The space's backlog laid out like ClickUp's (one table, grouped by a field), in Lava Up's dark theme.
	let { data }: PageProps = $props();
	const shell = getShellState();
	const backlog = new BacklogState(
		getAppProvider(),
		untrack(() => data.backlog)
	);
	const actions = new TaskActions(getAppProvider(), backlog, null);
	const view = new SprintViewState({ hidden: ['due', 'list'] });
	const user = getUserProvider();
	// The backlog's points lock: who it hides the points from, and who is looking.
	$effect(() => {
		view.pointLockTarget = {
			kind: 'backlog',
			workspaceId: data.space.id,
			groupIds: data.lists.map((list) => list.id)
		};
		view.pointLock = data.pointLock;
		view.viewerId = user.me?.id ?? null;
	});
	const today = todayIso();
	let groupBy = $state<GroupBy>({ kind: 'list' });
	setTaskActions(actions);

	$effect(() => {
		const next = data.backlog;

		untrack(() => {
			backlog.hydrate(next);
			view.selected = [];
		});
	});

	const context = $derived<GroupingContext>({
		lists: data.lists,
		statuses: data.statuses,
		fields: data.fields,
		epics: data.epics
	});
	const statusesFor = (groupId: string) => data.statuses[groupId] ?? [];
	const people = $derived<AssigneeResponse[]>([
		...new Map(
			backlog.tasks.flatMap((task) => task.assignees).map((person) => [person.user_id, person])
		).values()
	]);
	const groupIds = $derived(groupTasks(backlog.tasks, groupBy, context).map((group) => group.id));

	function setGroupBy(next: GroupBy): void {
		groupBy = next;
		view.groupColumn = next.kind === 'field';
		view.setHidden('list', next.kind === 'list'); // the list is the group, no need for the column
		view.setHidden('epic', next.kind === 'epic');
		view.collapsed = [];
	}

	function onDrop(taskId: string, target: DropTarget): void {
		const task = backlog.tasks.find((item) => item.id === taskId);

		if (task === undefined || target.kind === 'sprint') return;
		if (groupBy.kind === 'list' && target.zone !== task.group_id) return; // tasks stay in their list
		const group = groupTasks(backlog.tasks, groupBy, context).find(
			(item) => item.id === target.zone
		);
		const sameList = sortTasks(
			(group?.tasks ?? []).filter((item) => item.group_id === task.group_id),
			null
		);
		const place = placement(sameList, taskId, target);

		if (place === null) return;
		const status =
			groupBy.kind === 'status'
				? (statusesFor(task.group_id).find((item) => `status:${item.name}` === target.zone) ?? null)
				: null;

		actions
			.move(task, place.afterId, place.beforeId, status)
			.catch((error: unknown) => toast.error(describeApiError(error, 'Could not move the task.')));
	}
	const drag = new RowDrag(onDrop);
	setRowDrag(drag);
	$effect(() => {
		drag.enabled = view.sort === null;
	});

	function addTask(listId: string | null = data.lists[0]?.id ?? null): void {
		if (groupBy.kind !== 'list') setGroupBy({ kind: 'list' });
		view.addingIn = listId;
	}

	/** The detailed create dialog (a task with details, or an epic). */
	let creating = $state(false);
	let createKind = $state<CreateKind>('task');

	// "+ Task": with several lists the user picks one; with a single list the task goes there.
	let choosingList = $state(false);

	function startTask(): void {
		if (data.lists.length > 1) choosingList = true;
		else addTask();
	}

	// `?add=<listId>` (the sidebar's `+`): open the new-task row in that list's group.
	$effect(() => {
		const listId = page.url.searchParams.get('add');

		if (listId !== null && data.lists.some((list) => list.id === listId))
			untrack(() => addTask(listId));
	});
</script>

<svelte:head><title>{data.space.name} · Backlog — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-6 pt-3">
		<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
			<span
				class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
				aria-hidden="true"
			>
				{data.space.name.slice(0, 1).toUpperCase()}
			</span>
			<span class="truncate text-ink2">{data.space.name}</span>
			<span class="text-ink3">/</span>
			<ArchiveIcon class="size-4 text-ink2" />
			<h1 class="text-[15px] font-semibold text-ink">Backlog</h1>
		</nav>
		<Button
			variant="ghost"
			size="icon-sm"
			aria-pressed={shell.isFavorite(data.space.id)}
			aria-label="Favorite"
			onclick={() => shell.toggleFavorite(data.space.id)}
		>
			<StarIcon class={shell.isFavorite(data.space.id) ? 'fill-warn text-warn' : 'text-ink2'} />
		</Button>
		<span class="text-[12.5px] text-ink3 tnum">
			{backlog.tasks.length} tasks{#if !view.pointsHidden}
				· {sumPoints(backlog.tasks)} pts{/if}
		</span>
		<div class="ml-auto flex items-center gap-1">
			<Button variant="ghost" size="sm" class="text-ink2" href={automationsHref(data.space.id)}>
				<ZapIcon /> Automate
			</Button>
			<Button variant="ghost" size="sm" class="text-ink2" disabled><Share2Icon /> Share</Button>
			<Button variant="outline" size="sm" disabled>Manage</Button>
		</div>
	</header>
	<nav aria-label="Views" class="mt-1 flex shrink-0 items-center gap-1 border-b border-line2 px-6">
		<span
			aria-current="page"
			class="flex h-10 items-center gap-1.5 px-2.5 text-[13.5px] font-medium text-ink shadow-[inset_0_-2px_0_var(--color-lava2)]"
		>
			<span class="flex items-center gap-1.5 rounded-md bg-lava/15 px-1.5 py-1">
				<ListIcon class="size-4 text-lava2" /> List
			</span>
		</span>
		<span
			class="flex h-10 cursor-not-allowed items-center gap-1.5 px-2.5 text-[13.5px] text-ink3"
			aria-disabled="true"
			title="More backlog views come later"
		>
			<PlusIcon class="size-4" /> View
		</span>
	</nav>
	<BacklogToolbar
		{view}
		{groupBy}
		{groupIds}
		{people}
		tasks={backlog.tasks}
		fieldNames={groupableFields(context)}
		onGroupBy={setGroupBy}
		onAddTask={() => startTask()}
		onCreate={(kind: CreateKind) => {
			createKind = kind;
			creating = true;
		}}
	/>
	<ChooseListDialog
		bind:open={choosingList}
		lists={data.lists}
		onChoose={(listId: string) => addTask(listId)}
	/>
	<div class="min-h-0 flex-1 overflow-auto pb-24">
		<BacklogTable
			tasks={backlog.tasks}
			{groupBy}
			{context}
			{view}
			{backlog}
			{today}
			{statusesFor}
		/>
	</div>
</div>

{#if data.lists[0] !== undefined}
	<CreateDialog
		bind:open={creating}
		bind:kind={createKind}
		workspaceId={data.space.id}
		lists={data.lists}
		listId={data.lists[0].id}
		onCreated={() => void refreshAll()}
	/>
{/if}

<BulkActionBar
	tasks={backlog.tasks.filter((task) => view.selected.includes(task.id))}
	{statusesFor}
	onClear={() => (view.selected = [])}
/>
