<script lang="ts">
	import RepeatIcon from '@lucide/svelte/icons/repeat';
	import type { RecurrenceResponse, TaskResponse, Unit } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { describeRecurrence, recurrenceRequest, UNITS, WEEKDAYS } from '../../../recurrence-text';
	import { saveThenRefresh } from '../save-then-refresh';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// Repeat (ClickUp's recurring tasks): every N days/weeks/months/years, on set weekdays or a day of
	// the month, either on a schedule or when the task is done. Needs a start or due date.
	type Props = { task: TaskResponse; recurrence: RecurrenceResponse | null; disabled?: boolean };
	let { task, recurrence, disabled = false }: Props = $props();

	const app = getAppProvider();
	const active = $derived(recurrence !== null && !recurrence.stopped ? recurrence : null);
	const dated = $derived(task.start_date !== null || task.due_date !== null);
	const SEGMENT = 'h-7 flex-1 px-2 text-[12px] font-normal';
	let open = $state(false);
	let every = $state(1);
	let unit = $state<Unit>('week');
	let weekdays = $state<number[]>([]);
	let monthDay = $state<number | null>(null);
	let onComplete = $state(false);
	let copySubtasks = $state(false);

	/** Opening the picker starts from the current rule. */
	function reset(): void {
		every = active?.every ?? 1;
		unit = active?.unit ?? 'week';
		weekdays = [...(active?.weekdays ?? [])];
		monthDay = active?.month_day ?? null;
		onComplete = active?.mode === 'on_complete';
		copySubtasks = active?.copy_subtasks ?? false;
	}

	function toggleDay(day: number): void {
		weekdays = weekdays.includes(day)
			? weekdays.filter((item) => item !== day)
			: [...weekdays, day];
	}

	async function save(): Promise<void> {
		const body = recurrenceRequest({ every, unit, weekdays, monthDay, onComplete, copySubtasks });

		if (
			await saveThenRefresh(
				() => app.api.recurrence.set(task.id, body),
				'Could not save the repeat.'
			)
		)
			open = false;
	}

	async function stop(): Promise<void> {
		if (await saveThenRefresh(() => app.api.recurrence.stop(task.id), 'Could not stop repeating.'))
			open = false;
	}
</script>

<Popover.Root
	bind:open
	onOpenChange={(next: boolean) => {
		if (next) reset();
	}}
>
	<Popover.Trigger class={FIELD_TRIGGER} aria-label="Repeat" {disabled}>
		{#if active === null}
			<span class={FIELD_EMPTY}>Empty</span>
		{:else}
			<RepeatIcon class="size-3.5 text-lava2" />
			<span class="truncate">{describeRecurrence(active)}</span>
		{/if}
	</Popover.Trigger>
	<Popover.Content align="start" class="grid w-80 gap-3 p-3">
		{#if !dated}
			<p class="text-[12px] text-ink3">Give the task a start or due date to make it repeat.</p>
		{:else}
			<div class="flex items-center gap-2 text-[13px] text-ink2">
				Every
				<Input
					type="number"
					min={1}
					max={99}
					bind:value={every}
					aria-label="Repeat every"
					class="h-7 w-16 text-[13px]"
				/>
			</div>
			<div class="flex gap-1" role="radiogroup" aria-label="Unit">
				{#each UNITS as option (option)}
					<Button
						variant="ghost"
						role="radio"
						aria-checked={unit === option}
						class={cn(SEGMENT, 'capitalize', unit === option && 'bg-lava/15 text-lava2')}
						onclick={() => (unit = option)}
					>
						{every === 1 ? option : `${option}s`}
					</Button>
				{/each}
			</div>
			{#if unit === 'week'}
				<div class="flex gap-1" aria-label="On weekdays">
					{#each WEEKDAYS as item (item.day)}
						<Button
							variant="ghost"
							aria-pressed={weekdays.includes(item.day)}
							class={cn(SEGMENT, 'px-0', weekdays.includes(item.day) && 'bg-lava/15 text-lava2')}
							onclick={() => toggleDay(item.day)}
						>
							{item.short.slice(0, 2)}
						</Button>
					{/each}
				</div>
			{:else if unit === 'month'}
				<div class="flex items-center gap-2 text-[13px] text-ink2">
					On day
					<Input
						type="number"
						min={1}
						max={31}
						bind:value={monthDay}
						placeholder="Same"
						aria-label="Day of the month"
						class="h-7 w-20 text-[13px]"
					/>
				</div>
			{/if}
			<div class="flex gap-1" role="radiogroup" aria-label="When">
				<Button
					variant="ghost"
					role="radio"
					aria-checked={!onComplete}
					class={cn(SEGMENT, !onComplete && 'bg-lava/15 text-lava2')}
					onclick={() => (onComplete = false)}
				>
					On schedule
				</Button>
				<Button
					variant="ghost"
					role="radio"
					aria-checked={onComplete}
					class={cn(SEGMENT, onComplete && 'bg-lava/15 text-lava2')}
					onclick={() => (onComplete = true)}
				>
					When done
				</Button>
			</div>
			<label class="flex items-center gap-2 text-[13px] text-ink2">
				<Checkbox bind:checked={copySubtasks} /> Copy subtasks and checklists
			</label>
			<div class="flex justify-end gap-2">
				{#if active !== null}
					<Button variant="ghost" size="sm" class="mr-auto text-bad" onclick={() => void stop()}>
						Stop repeating
					</Button>
				{/if}
				<Button size="sm" onclick={() => void save()}>Save</Button>
			</div>
		{/if}
	</Popover.Content>
</Popover.Root>
