<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { Button } from '#lib/components/ui/button/index.js';
	import AddTaskRow from '#lib/features/sprints/components/AddTaskRow.svelte';
	import { cn } from '#lib/utils.js';
	import {
		formatHours,
		monthLabel,
		monthTone,
		teamCapacity,
		workingWeeks,
		type MonthGroup
	} from '../planning';
	import type { PlanningState } from '../planning-state.svelte';
	import PlanningCalc from './PlanningCalc.svelte';
	import PlanningRow from './PlanningRow.svelte';

	type Props = {
		group: MonthGroup;
		planning: PlanningState;
		grid: string;
		months: readonly string[];
	};
	let { group, planning, grid, months }: Props = $props();

	const key = $derived(group.month ?? '');
	const collapsed = $derived(planning.isCollapsed(key));
	const adding = $derived(planning.addingIn === key);
	const tone = $derived(monthTone(group.month));
	const pill = $derived(
		`color: ${tone}; background: color-mix(in oklch, ${tone} 16%, transparent)`
	);
	const title = $derived(group.month === null ? 'No month' : monthLabel(group.month));
	const detail = $derived(
		group.month === null
			? null
			: `${String(workingWeeks(group.month))} weeks · ${formatHours(teamCapacity(planning.members, group.month))}`
	);
	const head = 'truncate px-2.5 text-[12px] font-medium text-ink3';
</script>

<section aria-label={`${title} tasks`} class="mt-5">
	<header class="group/header sticky left-0 z-[3] flex w-fit items-center gap-2 text-[13px]">
		<Button
			variant="ghost"
			class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover"
			aria-expanded={!collapsed}
			aria-label={collapsed ? `Expand ${title}` : `Collapse ${title}`}
			onclick={() => planning.toggleCollapsed(key)}
		>
			<ChevronDownIcon class={cn('size-4 transition-transform', collapsed && '-rotate-90')} />
		</Button>
		<span class="rounded-md px-2 py-0.5 text-[13px] font-semibold" style={pill}>
			{title}{#if detail !== null}<span class="font-normal opacity-80"> · {detail}</span>{/if}
		</span>
		<span class="text-ink2 tnum">{group.items.length}</span>
		<Button
			variant="ghost"
			class="flex size-6 items-center justify-center rounded-md font-normal text-ink2 opacity-0 group-hover/header:opacity-100 hover:bg-hover focus-visible:opacity-100"
			aria-label={`Add task to ${title}`}
			onclick={() => {
				planning.addingIn = key;
				if (collapsed) planning.toggleCollapsed(key);
			}}
		>
			<PlusIcon class="size-3.5" />
		</Button>
	</header>

	{#if !collapsed}
		<div role="table" class="mt-2 overflow-clip rounded-lg border border-line bg-panel">
			<div role="row" class="grid h-9 items-center pr-2" style={`grid-template-columns: ${grid}`}>
				<span class="sticky-cell left-0"></span>
				<div
					role="columnheader"
					class="sticky-cell left-[40px] flex items-center truncate text-[12px] font-medium text-ink3"
				>
					Name
				</div>
				<div role="columnheader" class={head}>Sprint</div>
				<div role="columnheader" class={head}>Assignee</div>
				<div role="columnheader" class={head}>Status</div>
				<div role="columnheader" class={head}>Time tracked</div>
				{#each planning.numberFields as field (field.id)}
					<div role="columnheader" class={head}>{field.name}</div>
				{/each}
				<div role="columnheader" class={head}>Time estimate</div>
				<span></span>
			</div>

			{#each group.items as item (item.task.id)}
				<PlanningRow {item} {planning} {grid} {months} />
			{:else}
				<p class="border-t border-line2 px-9 py-3 text-[12.5px] text-ink3">
					Nothing planned in this month yet.
				</p>
			{/each}

			{#if adding}
				<AddTaskRow
					saving={planning.isSaving}
					onCreate={(name: string) => planning.create(name, group.month)}
					onClose={() => (planning.addingIn = null)}
				/>
			{/if}

			<div
				role="row"
				class="group/footer grid h-10 items-center border-t border-line2 pr-2 text-[12.5px]"
				style={`grid-template-columns: ${grid}`}
			>
				<span class="sticky-cell left-0"></span>
				<div class="sticky-cell left-[40px] flex items-center">
					<Button
						variant="ghost"
						class="flex h-auto w-fit items-center justify-start gap-1.5 pl-0 font-normal text-ink3 hover:text-ink"
						onclick={() => (planning.addingIn = key)}
					>
						<PlusIcon class="size-3.5" /> Add Task
					</Button>
				</div>
				<!-- Sprint column: nothing to calculate, but the cell keeps the footer aligned with the header. -->
				<span></span>
				<div class="px-1">
					<PlanningCalc column="assignee" label="Assignee" {planning} items={group.items} />
				</div>
				<div class="px-1">
					<PlanningCalc column="status" label="Status" {planning} items={group.items} />
				</div>
				<div class="px-1">
					<PlanningCalc column="tracked" label="Time tracked" {planning} items={group.items} />
				</div>
				{#each planning.numberFields as field (field.id)}
					<div class="px-1">
						<PlanningCalc
							column={`field:${field.id}`}
							label={field.name}
							{planning}
							items={group.items}
						/>
					</div>
				{/each}
				<div class="px-1">
					<PlanningCalc column="estimate" label="Time estimate" {planning} items={group.items} />
				</div>
				<span></span>
			</div>
		</div>
	{/if}
</section>
