<script lang="ts">
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import type { SprintViewState } from '#lib/features/sprints/sprint-view-state.svelte.js';
	import LockIcon from '@lucide/svelte/icons/lock';
	import AssigneeCell from './cells/AssigneeCell.svelte';
	import DueDateCell from './cells/DueDateCell.svelte';
	import EpicCell from './cells/EpicCell.svelte';
	import PointsCell from './cells/PointsCell.svelte';
	import PriorityCell from './cells/PriorityCell.svelte';
	import StatusCell from './cells/StatusCell.svelte';
	import SprintCell from './SprintCell.svelte';

	// The optional columns of a task row; every value cell is editable in place.
	type Props = {
		task: TaskResponse;
		view: SprintViewState;
		today: string;
		statuses: readonly StatusResponse[];
		/** The grouping field's value for this row (backlog grouped by a dropdown field). */
		groupPill?: { name: string; color: string } | null;
	};

	let { task, view, today, statuses, groupPill = null }: Props = $props();

	const shell = getShellState();
	const pill = (color: string) =>
		`color: ${color}; background: color-mix(in oklch, ${color} 18%, transparent)`;
</script>

{#if view.isVisible('status')}<div role="cell" class="min-w-0">
		<StatusCell {task} {statuses} />
	</div>{/if}
{#if view.isVisible('list')}<div role="cell" class="truncate text-[12.5px] text-ink2">
		{shell.listName(task.group_id) ?? '–'}
	</div>{/if}
{#if view.isVisible('sprint')}<div role="cell" class="min-w-0"><SprintCell {task} /></div>{/if}
{#if view.isVisible('epic')}<div role="cell" class="-ml-1.5 min-w-0"><EpicCell {task} /></div>{/if}
{#if view.isVisible('assignee')}<div role="cell" class="-ml-1.5 min-w-0">
		<AssigneeCell {task} />
	</div>{/if}
{#if view.isVisible('due')}<div role="cell" class="-ml-1.5 min-w-0">
		<DueDateCell {task} {today} />
	</div>{/if}
{#if view.isVisible('priority')}<div role="cell" class="-ml-1.5 min-w-0">
		<PriorityCell {task} />
	</div>{/if}
{#if view.isVisible('points')}<div role="cell" class="-ml-1.5 min-w-0">
		{#if view.pointsHidden}
			<span
				class="flex h-7 items-center gap-1 px-1.5 text-[12.5px] text-ink3"
				title="Sprint points are hidden from you"
				aria-label="Sprint points hidden"
			>
				<LockIcon class="size-3" /> ••
			</span>
		{:else}
			<PointsCell {task} />
		{/if}
	</div>{/if}
{#if view.isVisible('group')}
	<div role="cell">
		{#if groupPill !== null}
			<span
				class="inline-flex w-full max-w-[140px] truncate rounded px-2 py-0.5 text-[11.5px] font-semibold uppercase"
				style={pill(groupPill.color)}
			>
				{groupPill.name}
			</span>
		{:else}
			<span class="text-ink3">–</span>
		{/if}
	</div>
{/if}
