<script lang="ts">
	import CalendarPlusIcon from '@lucide/svelte/icons/calendar-plus';
	import { parseDate, type DateValue } from '@internationalized/date';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { addDays } from '#lib/features/sprints/calendar/month-grid.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { dueTone, formatDay } from '#lib/features/sprints/sprint-list.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import { CELL_TRIGGER } from './cell-classes';

	// Due date with the shadcn Calendar; quick picks and Clear underneath.
	type Props = { task: TaskResponse; today: string };
	let { task, today }: Props = $props();

	const actions = getTaskActions();
	let open = $state(false);

	const tone = $derived(dueTone(task.due_date, today, task.status.category === 'completed'));
	const selected = $derived(task.due_date === null ? undefined : parseDate(task.due_date));

	function save(dueDate: string | null): void {
		open = false;
		actions
			.setDueDate(task, dueDate)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the due date.'))
			);
	}

	function onPick(value: DateValue | undefined): void {
		if (value !== undefined) save(value.toString());
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger class={cn(CELL_TRIGGER, 'tnum')} aria-label={`Due date of ${task.key}`}>
		{#if task.due_date === null}
			<CalendarPlusIcon class="size-4 text-ink3" />
		{:else}
			<span class={cn(tone === 'overdue' && 'text-bad', tone === 'today' && 'text-warn')}>
				{formatDay(task.due_date)}
			</span>
		{/if}
	</Popover.Trigger>
	<Popover.Content align="start" class="w-auto p-2">
		<Calendar value={selected} onValueChange={onPick} class="p-0" />
		<div class="mt-2 flex items-center gap-1 border-t border-line2 pt-2">
			<Button variant="ghost" size="sm" onclick={() => save(today)}>Today</Button>
			<Button variant="ghost" size="sm" onclick={() => save(addDays(today, 1))}>Tomorrow</Button>
			<Button
				variant="ghost"
				size="sm"
				class="ml-auto text-ink3"
				disabled={task.due_date === null}
				onclick={() => save(null)}
			>
				Clear
			</Button>
		</div>
	</Popover.Content>
</Popover.Root>
