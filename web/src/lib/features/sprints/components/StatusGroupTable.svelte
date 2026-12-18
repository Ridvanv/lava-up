<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import TaskRow from '#lib/features/tasks/components/TaskRow.svelte';
	import { getRowDrag } from '#lib/features/tasks/row-drag.svelte.js';
	import { cn } from '#lib/utils.js';
	import { sortTasks, sumPoints, type StatusGroup } from '../sprint-list';
	import type { SprintTasksState } from '../sprint-tasks.svelte';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import AddTaskRow from './AddTaskRow.svelte';
	import ColumnCalc from './ColumnCalc.svelte';
	import ColumnPicker from './ColumnPicker.svelte';
	import ColumnHeaderMenu from './ColumnHeaderMenu.svelte';
	import PointsLockButton from './PointsLockButton.svelte';
	import { listColumns, listGrid } from './list-grid';

	type Props = {
		group: StatusGroup;
		view: SprintViewState;
		tasks: SprintTasksState;
		statuses: StatusGroup['status'][];
		today: string;
		highlightKey: string | null;
	};
	let { group, view, tasks, statuses, today, highlightKey }: Props = $props();

	const drag = getRowDrag();
	const columns = $derived(listColumns(view));
	const grid = $derived(listGrid(columns));
	const rows = $derived(
		sortTasks(
			group.tasks.filter((task) => view.matches(task)),
			view.sort
		)
	);
	const ids = $derived(rows.map((task) => task.id));
	const allSelected = $derived(rows.length > 0 && ids.every((id) => view.selected.includes(id)));
	const collapsed = $derived(view.isCollapsed(group.status.id));
	const adding = $derived(view.addingIn === group.status.id);
	const zone = $derived(group.status.id);
	const endTarget = $derived({ kind: 'zone', zone } as const);
	const statusTint = $derived(
		`color: ${group.status.color}; background: color-mix(in oklch, ${group.status.color} 16%, transparent)`
	);
</script>

<section aria-label={`${group.status.name} tasks`} class="mt-6">
	<header
		class="sticky left-0 z-[3] flex w-fit items-center gap-2 text-[13px]"
		data-drop="zone"
		data-zone={zone}
		role="presentation"
	>
		<Button
			variant="ghost"
			class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover"
			aria-expanded={!collapsed}
			aria-label={collapsed ? `Expand ${group.status.name}` : `Collapse ${group.status.name}`}
			onclick={() => view.toggleCollapsed(group.status.id)}
		>
			<ChevronDownIcon class={cn('size-4 transition-transform', collapsed && '-rotate-90')} />
		</Button>
		<span
			class={cn(
				'flex items-center gap-1.5 rounded-md px-2 py-0.5 text-[12px] font-bold uppercase',
				drag?.isTarget(endTarget) && 'ring-2 ring-lava2'
			)}
			style={statusTint}
		>
			<StatusIcon category={group.status.category} color={group.status.color} class="size-3.5" />
			{group.status.name}
		</span>
		<span class="text-ink2 tnum">{rows.length}</span>
		{#if !view.pointsHidden}<span class="text-ink3 tnum">· {sumPoints(rows)} pts</span>{/if}
		<Button
			variant="ghost"
			class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover"
			aria-label={`Add task to ${group.status.name}`}
			onclick={() => (view.addingIn = group.status.id)}
		>
			<PlusIcon class="size-3.5" />
		</Button>
	</header>

	{#if !collapsed}
		<div role="table" class="mt-2 overflow-clip rounded-lg border border-line bg-panel">
			<div
				role="row"
				class="group/header grid h-9 items-center pr-2"
				style={`grid-template-columns: ${grid}`}
			>
				<div role="columnheader" class="sticky-cell left-0 flex items-center justify-center pl-4">
					<Checkbox
						checked={allSelected}
						aria-label={`Select all ${group.status.name} tasks`}
						class={cn(!allSelected && view.selected.length === 0 && 'opacity-60')}
						onCheckedChange={(checked: boolean) => view.setSelected(ids, checked)}
					/>
				</div>
				{#each columns as column (column)}
					<div
						role="columnheader"
						class={column === 'name'
							? 'sticky-cell left-[44px] flex items-center'
							: '-ml-1.5 flex min-w-0 items-center'}
					>
						<ColumnHeaderMenu {column} {view} class="min-w-0" />
						{#if column === 'points'}<PointsLockButton {view} />{/if}
					</div>
				{/each}
				<div role="columnheader" class="flex justify-end"><ColumnPicker {view} /></div>
			</div>

			{#each rows as task (task.id)}
				<TaskRow
					{task}
					{view}
					{grid}
					{today}
					{zone}
					{statuses}
					selected={view.selected.includes(task.id)}
					selecting={view.selected.length > 0}
					highlighted={task.key === highlightKey}
					onSelect={(selected: boolean) => view.setSelected([task.id], selected)}
				/>
			{:else}
				<p class="border-t border-line2 px-9 py-3 text-[12.5px] text-ink3">
					No task matches the current filters.
				</p>
			{/each}

			{#if adding}
				<AddTaskRow
					saving={tasks.isSaving}
					onCreate={(title: string) => tasks.create(title, group.status.id)}
					onClose={() => (view.addingIn = null)}
				/>
			{/if}

			<!-- Footer: "Add Task", a drop zone for the end of the group, and per-column Calculate menus. -->
			<div
				role="row"
				tabindex="-1"
				class={cn(
					'group/footer grid h-10 items-center border-t border-line2 pr-2 text-[12.5px]',
					drag?.isTarget(endTarget) && 'shadow-[inset_0_2px_0_var(--color-lava2)]'
				)}
				style={`grid-template-columns: ${grid}`}
				data-drop="zone"
				data-zone={zone}
			>
				<span class="sticky-cell left-0"></span>
				{#each columns as column (column)}
					{#if column === 'name'}
						<div class="sticky-cell left-[44px] flex items-center">
							<Button
								variant="ghost"
								class="flex h-auto w-fit items-center justify-start gap-1.5 pl-1 font-normal text-ink3 hover:text-ink"
								onclick={() => (view.addingIn = group.status.id)}
							>
								<PlusIcon class="size-3.5" /> Add Task
							</Button>
						</div>
					{:else}
						<div class="-ml-1.5"><ColumnCalc {column} {view} tasks={rows} /></div>
					{/if}
				{/each}
				<span></span>
			</div>
		</div>
	{/if}
</section>
