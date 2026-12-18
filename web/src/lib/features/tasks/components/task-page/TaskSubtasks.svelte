<script lang="ts">
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { toast } from 'svelte-sonner';
	import { Input } from '#lib/components/ui/input/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import AssigneeCell from '../cells/AssigneeCell.svelte';
	import DueDateCell from '../cells/DueDateCell.svelte';
	import PointsCell from '../cells/PointsCell.svelte';
	import PriorityCell from '../cells/PriorityCell.svelte';
	import StatusCell from '../cells/StatusCell.svelte';

	// Subtasks as a small list (ClickUp): status, assignees, due date, priority and points edit in place with
	// the List view's cells; the name opens the subtask. New subtasks go into the same list.
	type Props = {
		parent: TaskResponse;
		subtasks: readonly TaskResponse[];
		statuses: readonly StatusResponse[];
		today: string;
		canEdit: boolean;
	};
	let { parent, subtasks, statuses, today, canEdit }: Props = $props();

	const app = getAppProvider();
	const COLUMNS =
		'grid grid-cols-[minmax(0,1fr)_8rem_6.5rem_6.5rem_7rem_4.5rem] items-center gap-x-3';
	const open = $derived(statuses.filter((status) => status.archived_at === null));
	let title = $state('');
	let saving = $state(false);
	const done = $derived(subtasks.filter((item) => item.status.category === 'completed').length);

	async function add(): Promise<void> {
		const next = title.trim();

		if (next === '' || saving) return;
		saving = true;
		try {
			await app.api.tasks.createGroupsTasks(parent.group_id, {
				title: next,
				parent_task_id: parent.id
			});
			title = '';
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not add the subtask.'));
		} finally {
			saving = false;
		}
	}
</script>

<section aria-label="Subtasks" class="grid gap-2">
	<div class="flex items-center gap-3">
		<h2 class="text-[14px] font-semibold text-ink">Subtasks</h2>
		{#if subtasks.length > 0}
			<span class="h-1.5 w-24 overflow-hidden rounded-full bg-hover" aria-hidden="true">
				<span
					class="block h-full rounded-full bg-ok"
					style={`width: ${String((done / subtasks.length) * 100)}%`}
				></span>
			</span>
			<span class="text-[12px] text-ink3 tnum">{done}/{subtasks.length}</span>
		{/if}
	</div>

	<div role="table" aria-label="Subtasks" class="overflow-hidden rounded-lg border border-line2">
		{#if subtasks.length > 0}
			<div
				role="row"
				class={cn(COLUMNS, 'h-8 border-b border-line2 bg-card2/40 px-2 text-[12px] text-ink3')}
			>
				<span role="columnheader" class="pl-8">Name</span>
				<span role="columnheader" class="px-2">Status</span>
				<span role="columnheader" class="px-2">Assignee</span>
				<span role="columnheader" class="px-2">Due date</span>
				<span role="columnheader" class="px-2">Priority</span>
				<span role="columnheader" class="px-2">Points</span>
			</div>
		{/if}
		{#each subtasks as subtask (subtask.id)}
			<div role="row" class={cn(COLUMNS, 'h-10 border-b border-line2 px-2 hover:bg-hover/50')}>
				<div role="cell" class="flex min-w-0 items-center gap-1.5">
					<StatusCell task={subtask} statuses={open} variant="icon" />
					<a
						href={resolve('/(protected)/tasks/[taskId]', { taskId: subtask.id })}
						class={cn(
							'min-w-0 truncate text-[13px] text-ink hover:underline',
							subtask.status.category === 'completed' && 'text-ink3 line-through'
						)}
					>
						{subtask.title}
					</a>
				</div>
				<div role="cell" class="min-w-0"><StatusCell task={subtask} statuses={open} /></div>
				<div role="cell" class="min-w-0"><AssigneeCell task={subtask} /></div>
				<div role="cell" class="min-w-0"><DueDateCell task={subtask} {today} /></div>
				<div role="cell" class="min-w-0"><PriorityCell task={subtask} /></div>
				<div role="cell" class="min-w-0"><PointsCell task={subtask} /></div>
			</div>
		{/each}
		{#if canEdit}
			<form
				class="flex h-10 items-center gap-2 px-3"
				onsubmit={(event) => {
					event.preventDefault();
					void add();
				}}
			>
				<PlusIcon class="size-3.5 text-ink3" />
				<Input
					bind:value={title}
					maxlength={500}
					placeholder="Add subtask — press Enter"
					aria-label="New subtask"
					disabled={saving}
					class="h-8 flex-1 border-transparent bg-transparent px-1 text-[13px] text-ink placeholder:text-ink3 focus-visible:border-line"
				/>
			</form>
		{/if}
	</div>
</section>
