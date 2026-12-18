<script lang="ts">
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import ColumnHeaderMenu from '../components/ColumnHeaderMenu.svelte';
	import PointsLockButton from '../components/PointsLockButton.svelte';
	import ColumnPicker from '../components/ColumnPicker.svelte';
	import { gridMinWidth, listColumns, listGrid } from '../components/list-grid';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import type { BacklogState } from './backlog-state.svelte';
	import BacklogGroup from './BacklogGroup.svelte';
	import { groupByLabel, groupTasks, type GroupBy, type GroupingContext } from './grouping';

	// ClickUp's backlog layout, dark: ONE table, a single sticky header row, groups as plain sections.
	type Props = {
		tasks: readonly TaskResponse[];
		groupBy: GroupBy;
		context: GroupingContext;
		view: SprintViewState;
		backlog: BacklogState;
		today: string;
		statusesFor: (groupId: string) => readonly StatusResponse[];
	};
	let { tasks, groupBy, context, view, backlog, today, statusesFor }: Props = $props();

	const columns = $derived(listColumns(view));
	const grid = $derived(listGrid(columns));
	// Row padding (8px) plus this table's own side padding (2 × 24px).
	const minWidth = $derived(gridMinWidth(grid, 56));
	const groups = $derived(groupTasks(tasks, groupBy, context));
</script>

<div role="table" aria-label="Backlog" class="px-6" style:min-width={`${String(minWidth)}px`}>
	<div
		role="row"
		class="group/header sticky top-0 z-10 grid h-9 items-center border-b border-line bg-panel pr-2"
		style={`grid-template-columns: ${grid}`}
	>
		<span class="sticky-cell left-0"></span>
		{#each columns as column (column)}
			<div
				role="columnheader"
				class={column === 'name'
					? 'sticky-cell left-[44px] flex items-center'
					: '-ml-1.5 flex min-w-0 items-center'}
			>
				{#if column === 'group'}
					<span class="px-1.5 text-[12px] text-ink2">{groupByLabel(groupBy)}</span>
				{:else}
					<ColumnHeaderMenu {column} {view} class="min-w-0" />
					{#if column === 'points'}<PointsLockButton {view} />{/if}
				{/if}
			</div>
		{/each}
		<div role="columnheader" class="flex justify-end"><ColumnPicker {view} /></div>
	</div>
	{#each groups as group (group.id)}
		<BacklogGroup
			{group}
			{groupBy}
			{context}
			{columns}
			{grid}
			{view}
			{backlog}
			{today}
			{statusesFor}
		/>
	{:else}
		<p class="py-10 text-center text-[13px] text-ink3">Nothing in the backlog.</p>
	{/each}
</div>
