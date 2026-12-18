<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import XIcon from '@lucide/svelte/icons/x';
	import { parseDate, type DateValue } from '@internationalized/date';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { cn } from '#lib/utils.js';
	import { CHIP } from './chip-classes';

	// A property chip for one date: "Due date" until picked, then the day with a × to clear it.
	type Props = {
		label: string;
		value: string | null;
		invalid?: boolean;
		onChange: (value: string | null) => void;
	};
	let { label, value, invalid = false, onChange }: Props = $props();

	let open = $state(false);
	const picked = $derived<DateValue | undefined>(value === null ? undefined : parseDate(value));

	function pick(next: DateValue | undefined): void {
		if (next === undefined) return;
		onChange(next.toString());
		open = false;
	}
</script>

<span
	class={cn(
		'inline-flex items-center rounded-md',
		value !== null && 'border border-line',
		invalid && 'border-bad'
	)}
>
	<Popover.Root bind:open>
		<Popover.Trigger
			class={cn(CHIP, value !== null && 'border-0 text-ink', invalid && 'border-bad text-bad')}
			aria-label={value === null ? label : `${label}: ${formatDay(value)}`}
		>
			<CalendarIcon class="size-3.5" />
			{value === null ? label : formatDay(value)}
		</Popover.Trigger>
		<Popover.Content align="start" class="w-auto p-2">
			<Calendar value={picked} onValueChange={pick} class="p-0" />
		</Popover.Content>
	</Popover.Root>
	{#if value !== null}
		<Button
			variant="ghost"
			size="icon-xs"
			class="mr-1 size-5 rounded text-ink3 hover:text-ink"
			aria-label={`Clear ${label.toLowerCase()}`}
			onclick={() => onChange(null)}
		>
			<XIcon class="size-3" />
		</Button>
	{/if}
</span>
