<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import PlayIcon from '@lucide/svelte/icons/circle-play';
	import HourglassIcon from '@lucide/svelte/icons/hourglass';
	import SplitIcon from '@lucide/svelte/icons/git-fork';
	import { toast } from 'svelte-sonner';
	import { resolve } from '$app/paths';
	import type { PlanningItemResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import AssigneeCell from '#lib/features/tasks/components/cells/AssigneeCell.svelte';
	import StatusCell from '#lib/features/tasks/components/cells/StatusCell.svelte';
	import { formatEuro, formatMinutes, monthLabel, parseDuration } from '../planning';
	import { numberValue, type PlanningState } from '../planning-state.svelte';
	import InlineValue from './InlineValue.svelte';
	import SprintStageCell from './SprintStageCell.svelte';

	type Props = {
		item: PlanningItemResponse;
		planning: PlanningState;
		grid: string;
		/** Months offered by "Move to month". */
		months: readonly string[];
	};
	let { item, planning, grid, months }: Props = $props();

	const task = $derived(item.task);
	const href = $derived(resolve('/(protected)/tasks/[taskId]', { taskId: task.id }));

	function fail(message: string) {
		return (error: unknown) => toast.error(describeApiError(error, message));
	}

	async function saveEstimate(minutes: number | null): Promise<void> {
		try {
			const own = await planning.ownEstimate(task.id);

			await planning.setEstimate(task.id, minutes, own);
		} catch (error) {
			fail('Could not change the estimate.')(error);
		}
	}

	async function saveNumber(fieldId: string, name: string, next: number | null): Promise<void> {
		try {
			await planning.setNumber(task, fieldId, next);
		} catch (error) {
			fail(`Could not change ${name}.`)(error);
		}
	}

	function parseEstimate(raw: string): number | null | undefined {
		return raw.trim() === '' ? null : (parseDuration(raw) ?? undefined);
	}

	function parseMoney(raw: string): number | null | undefined {
		const text = raw.trim().replace(/[€\s]/g, '').replace(/\./g, '').replace(',', '.');

		if (text === '') return null;
		const value = Number(text);

		return Number.isNaN(value) ? undefined : value;
	}

	function move(month: string | null): void {
		planning.setMonth(task.id, month).catch(fail('Could not move the task.'));
	}
</script>

<div
	role="row"
	class="group/row grid h-11 items-center border-t border-line2 pr-2 row-tint hover:bg-hover/40"
	style={`grid-template-columns: ${grid}`}
>
	<div role="cell" class="sticky-cell left-0 flex items-center justify-center pl-2">
		<StatusCell {task} statuses={planning.statuses} variant="icon" />
	</div>
	<div role="cell" class="sticky-cell left-[40px] flex min-w-0 items-center gap-2 pr-3">
		<a {href} class="truncate text-[13.5px] font-medium text-ink hover:underline">{task.title}</a>
		{#if task.subtask_count > 0}
			<span class="flex shrink-0 items-center gap-1 text-[12px] text-ink3 tnum" title="Subtasks">
				<SplitIcon class="size-3.5" />{task.subtask_count}
			</span>
		{/if}
		{#if task.checklist.total > 0}
			<span class="flex shrink-0 items-center gap-1 text-[12px] text-ink3 tnum" title="Checklist">
				<ListChecksIcon class="size-3.5" />{task.checklist.done}/{task.checklist.total}
			</span>
		{/if}
	</div>
	<div role="cell" class="min-w-0"><SprintStageCell {item} {planning} /></div>
	<div role="cell" class="-ml-1.5 min-w-0"><AssigneeCell {task} /></div>
	<div role="cell" class="min-w-0"><StatusCell {task} statuses={planning.statuses} /></div>
	<div role="cell" class="min-w-0">
		<a
			{href}
			class="mx-1 flex h-8 items-center gap-1.5 rounded-md border border-transparent px-1.5 text-[13px] tnum hover:border-line"
		>
			<PlayIcon class="size-4 text-ink3" />
			{#if item.tracked_seconds > 0}
				<span class="text-ink">{formatMinutes(item.tracked_seconds / 60)}</span>
			{:else}
				<span class="text-ink3">Add time</span>
			{/if}
		</a>
	</div>
	{#each planning.numberFields as field (field.id)}
		{@const value = numberValue(task, field.id)}
		<div role="cell" class="min-w-0">
			<InlineValue
				label={`${field.name} of ${task.key}`}
				display={value === null ? '' : formatEuro(value)}
				initial={value === null ? '' : String(value)}
				placeholder="–"
				parse={parseMoney}
				onSave={(next: number | null) => saveNumber(field.id, field.name, next)}
			/>
		</div>
	{/each}
	<div role="cell" class="flex min-w-0 items-center">
		<HourglassIcon class="ml-1.5 size-3.5 shrink-0 text-ink3" />
		<InlineValue
			label={`Time estimate of ${task.key}`}
			display={item.estimate_minutes > 0 ? formatMinutes(item.estimate_minutes) : ''}
			initial={item.estimate_minutes > 0 ? formatMinutes(item.estimate_minutes) : ''}
			placeholder="Estimate"
			parse={parseEstimate}
			onSave={saveEstimate}
		/>
	</div>
	<div role="cell" class="flex justify-end">
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				class="flex size-7 items-center justify-center rounded-md text-ink3 opacity-0 group-hover/row:opacity-100 hover:bg-hover hover:text-ink focus-visible:opacity-100 data-[state=open]:opacity-100"
				aria-label={`Actions for ${task.key}`}
			>
				<EllipsisIcon class="size-4" />
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="end" class="w-56">
				<DropdownMenu.Label>Move to month</DropdownMenu.Label>
				{#each months as month (month)}
					<DropdownMenu.Item disabled={month === item.planned_month} onSelect={() => move(month)}>
						<CalendarIcon />
						{monthLabel(month)}
					</DropdownMenu.Item>
				{/each}
				<DropdownMenu.Separator />
				<DropdownMenu.Item disabled={item.planned_month === null} onSelect={() => move(null)}>
					<CalendarIcon /> No month
				</DropdownMenu.Item>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	</div>
</div>
