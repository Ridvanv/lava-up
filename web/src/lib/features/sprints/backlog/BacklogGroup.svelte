<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { StatusResponse } from '@lavaup/sdk/rest';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import TaskRow from '#lib/features/tasks/components/TaskRow.svelte';
	import { getRowDrag } from '#lib/features/tasks/row-drag.svelte.js';
	import { cn } from '#lib/utils.js';
	import AddTaskRow from '../components/AddTaskRow.svelte';
	import ColumnCalc from '../components/ColumnCalc.svelte';
	import { sortTasks, sumPoints, type ColumnId } from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import type { BacklogState } from './backlog-state.svelte';
	import { fieldOption, type GroupBy, type GroupingContext, type TaskGroup } from './grouping';

	// One group of the ClickUp-style backlog table: pill header, rows, then the per-column calculations.
	type Props = {
		group: TaskGroup;
		groupBy: GroupBy;
		context: GroupingContext;
		columns: readonly ColumnId[];
		grid: string;
		view: SprintViewState;
		backlog: BacklogState;
		today: string;
		statusesFor: (groupId: string) => readonly StatusResponse[];
	};
	let { group, groupBy, context, columns, grid, view, backlog, today, statusesFor }: Props =
		$props();

	const drag = getRowDrag();
	const rows = $derived(
		sortTasks(
			group.tasks.filter((task) => view.matches(task)),
			view.sort
		)
	);
	const ids = $derived(rows.map((task) => task.id));
	const allSelected = $derived(rows.length > 0 && ids.every((id) => view.selected.includes(id)));
	const collapsed = $derived(view.isCollapsed(group.id));
	const zone = $derived(group.id);
	const endTarget = $derived({ kind: 'zone', zone } as const);
	const canAdd = $derived(groupBy.kind === 'list');
	const pill = $derived(
		`color: ${group.color}; background: color-mix(in oklch, ${group.color} 18%, transparent)`
	);
</script>

<div role="rowgroup" aria-label={group.label} class="pt-5 first:pt-2">
	<div
		role="row"
		tabindex="-1"
		class={cn(
			'sticky left-0 z-[3] flex h-9 w-fit items-center gap-2 pl-1 text-[13px]',
			drag?.isTarget(endTarget) && 'rounded-md ring-1 ring-lava2'
		)}
		data-drop="zone"
		data-zone={zone}
	>
		<Button
			variant="ghost"
			class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover"
			aria-expanded={!collapsed}
			aria-label={collapsed ? `Expand ${group.label}` : `Collapse ${group.label}`}
			onclick={() => view.toggleCollapsed(group.id)}
		>
			<ChevronDownIcon class={cn('size-4 transition-transform', collapsed && '-rotate-90')} />
		</Button>
		<Checkbox
			checked={allSelected}
			aria-label={`Select all of ${group.label}`}
			class={cn(rows.length === 0 && 'invisible')}
			onCheckedChange={(checked: boolean) => view.setSelected(ids, checked)}
		/>
		<span class="rounded px-2 py-0.5 text-[12px] font-bold uppercase" style={pill}>
			{group.label}
		</span>
		<span class="text-ink2 tnum">{rows.length}</span>
		{#if !view.pointsHidden}<span class="text-ink3 tnum">· {sumPoints(rows)} pts</span>{/if}
		{#if canAdd}
			<Button
				variant="ghost"
				class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover"
				aria-label={`Add task to ${group.label}`}
				onclick={() => (view.addingIn = group.id)}
			>
				<PlusIcon class="size-3.5" />
			</Button>
		{/if}
	</div>
	{#if !collapsed}
		{#each rows as task (task.id)}
			<TaskRow
				{task}
				{view}
				{grid}
				{today}
				zone={group.id}
				statuses={statusesFor(task.group_id)}
				groupPill={groupBy.kind === 'field' ? fieldOption(task, groupBy.name, context) : null}
				selected={view.selected.includes(task.id)}
				selecting={view.selected.length > 0}
				onSelect={(selected: boolean) => view.setSelected([task.id], selected)}
			/>
		{/each}
		{#if canAdd && view.addingIn === group.id}
			<AddTaskRow
				saving={backlog.isSaving}
				onCreate={(title: string) => backlog.create(group.id, title)}
				onClose={() => (view.addingIn = null)}
			/>
		{/if}
		<div
			role="row"
			tabindex="-1"
			class={cn(
				'group/footer grid h-9 items-center border-t border-line2 pr-2 text-[12.5px]',
				drag?.isTarget(endTarget) && 'shadow-[inset_0_2px_0_var(--color-lava2)]'
			)}
			style={`grid-template-columns: ${grid}`}
			data-drop="zone"
			data-zone={zone}
		>
			<span class="sticky-cell left-0"></span>
			{#each columns as column (column)}
				{#if column === 'name'}
					{#if canAdd}
						<div class="sticky-cell left-[44px] flex items-center">
							<Button
								variant="ghost"
								class="flex h-auto w-fit items-center justify-start gap-1.5 pl-1 font-normal text-ink3 hover:text-ink"
								onclick={() => (view.addingIn = group.id)}
							>
								<PlusIcon class="size-3.5" /> Add Task
							</Button>
						</div>
					{:else}
						<span class="sticky-cell left-[44px]"></span>
					{/if}
				{:else if column === 'group'}
					<span></span>
				{:else}
					<div class="-ml-1.5"><ColumnCalc {column} {view} tasks={rows} /></div>
				{/if}
			{/each}
			<span></span>
		</div>
	{/if}
</div>
