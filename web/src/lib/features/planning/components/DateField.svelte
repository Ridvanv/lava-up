<script lang="ts">
	import { parseDate, type DateValue } from '@internationalized/date';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { cn } from '#lib/utils.js';

	/** A labelled `YYYY-MM-DD` date picked from a calendar popover. */
	type Props = { id: string; label: string; value: string; error?: string | undefined };
	let { id, label, value = $bindable(''), error }: Props = $props();

	let open = $state(false);
	const field =
		'h-9 w-full rounded-lg border border-line bg-card2/45 px-2.5 text-left text-[13.5px] font-normal text-ink outline-none tnum focus-visible:border-lava aria-invalid:border-bad';

	function pick(next: DateValue | undefined): void {
		if (next === undefined) return;
		value = next.toString();
		open = false;
	}
</script>

<Field.Field data-invalid={error !== undefined} class="gap-2">
	<Field.Label for={id} class="text-[12.5px] font-medium text-ink">{label}</Field.Label>
	<Popover.Root bind:open>
		<Popover.Trigger {id} aria-invalid={error !== undefined} class={cn(field)}>
			{value === '' ? 'Pick a date' : formatDay(value)}
		</Popover.Trigger>
		<Popover.Content align="start" class="w-auto p-2">
			<Calendar
				value={value === '' ? undefined : parseDate(value)}
				onValueChange={pick}
				class="p-0"
			/>
		</Popover.Content>
	</Popover.Root>
	<Field.Error errors={error === undefined ? [] : [{ message: error }]} />
</Field.Field>
