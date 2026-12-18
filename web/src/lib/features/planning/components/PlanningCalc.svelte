<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import type { PlanningItemResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { calculationSchema } from '#lib/features/sprints/sprint-list.js';
	import { cn } from '#lib/utils.js';
	import {
		CALCULATION_LABELS,
		calculatePlanning,
		calculationsFor,
		type PlanningColumn
	} from '../planning-calc';
	import type { PlanningState } from '../planning-state.svelte';

	// Like the sprint tables' footer: "Calculate" appears on hover; a chosen result stays.
	type Props = {
		column: PlanningColumn;
		label: string;
		planning: PlanningState;
		items: readonly PlanningItemResponse[];
	};
	let { column, label, planning, items }: Props = $props();

	const kind = $derived(planning.calculation(column));
	const result = $derived(calculatePlanning(items, column, kind));

	function choose(value: string): void {
		const parsed = calculationSchema.safeParse(value);

		if (parsed.success) planning.setCalculation(column, parsed.data);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={cn(
			'flex h-7 max-w-full items-center gap-1 truncate rounded-md px-1.5 text-[12px] text-ink3 outline-none hover:bg-hover hover:text-ink focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover data-[state=open]:opacity-100',
			(kind === 'none' || result === null) && 'opacity-0 group-hover/footer:opacity-100'
		)}
		aria-label={`Calculate ${label}`}
	>
		{#if kind === 'none' || result === null}
			Calculate <ChevronDownIcon class="size-3" />
		{:else}
			{CALCULATION_LABELS[kind]}
			<span class="text-ink tnum">{result}</span>
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-44">
		<DropdownMenu.RadioGroup value={kind} onValueChange={choose}>
			{#each calculationsFor(column) as option (option)}
				<DropdownMenu.RadioItem value={option}>{CALCULATION_LABELS[option]}</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
