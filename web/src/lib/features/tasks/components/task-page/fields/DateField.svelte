<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import { parseDate, type DateValue } from '@internationalized/date';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { addDays } from '#lib/features/sprints/calendar/month-grid.js';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { cn } from '#lib/utils.js';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// One date of the "Start → Due" pair: a calendar with Today / Tomorrow / Clear.
	type Props = {
		value: string | null;
		label: string;
		today: string;
		/** Text colour for the date (overdue, due today). */
		tone?: string;
		disabled?: boolean;
		onSave: (next: string | null) => void;
	};
	let { value, label, today, tone, disabled = false, onSave }: Props = $props();

	let open = $state(false);

	function save(next: string | null): void {
		open = false;
		onSave(next);
	}

	function onPick(picked: DateValue | undefined): void {
		if (picked !== undefined) save(picked.toString());
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger class={cn(FIELD_TRIGGER, 'tnum')} aria-label={`${label} date`} {disabled}>
		<CalendarIcon class="size-3.5 text-ink3" />
		{#if value === null}
			<span class={FIELD_EMPTY}>{label}</span>
		{:else}
			<span class={tone}>{formatDay(value)}</span>
		{/if}
	</Popover.Trigger>
	<Popover.Content align="start" class="w-auto p-2">
		<Calendar
			value={value === null ? undefined : parseDate(value)}
			onValueChange={onPick}
			class="p-0"
		/>
		<div class="mt-2 flex items-center gap-1 border-t border-line2 pt-2">
			<Button variant="ghost" size="sm" onclick={() => save(today)}>Today</Button>
			<Button variant="ghost" size="sm" onclick={() => save(addDays(today, 1))}>Tomorrow</Button>
			<Button
				variant="ghost"
				size="sm"
				class="ml-auto text-ink3"
				disabled={value === null}
				onclick={() => save(null)}
			>
				Clear
			</Button>
		</div>
	</Popover.Content>
</Popover.Root>
