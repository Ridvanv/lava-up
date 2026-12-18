<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { cn } from '#lib/utils.js';
	import {
		calculate,
		CALCULATION_LABELS,
		NUMBER_CALCULATIONS,
		VALUE_CALCULATIONS,
		calculationSchema,
		type ColumnId
	} from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// ClickUp-style footer: "Calculate" appears under a column on hover; once chosen the result stays.
	type Props = { column: ColumnId; view: SprintViewState; tasks: readonly TaskResponse[] };
	let { column, view, tasks }: Props = $props();

	const kind = $derived(view.calculations[column]);
	const result = $derived(calculate(tasks, column, kind));
	const options = $derived(column === 'points' ? NUMBER_CALCULATIONS : VALUE_CALCULATIONS);
</script>

{#if column === 'points' && view.pointsHidden}
	<span
		class="flex h-7 items-center px-1.5 text-[11.5px] text-ink3"
		title="Sprint points are hidden from you"
	>
		Hidden
	</span>
{:else}
	<DropdownMenu.Root>
		<DropdownMenu.Trigger
			class={cn(
				'flex h-7 items-center gap-1 rounded-md px-1.5 text-[11.5px] text-ink3 outline-none hover:bg-hover hover:text-ink focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover data-[state=open]:opacity-100',
				kind === 'none' && 'opacity-0 group-hover/footer:opacity-100'
			)}
			aria-label={`Calculate ${column}`}
		>
			{#if kind === 'none' || result === null}
				Calculate <ChevronDownIcon class="size-3" />
			{:else}
				<span class="uppercase">{CALCULATION_LABELS[kind]}</span>
				<span class="font-semibold text-ink2 tnum">{result}</span>
			{/if}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="w-44">
			<DropdownMenu.RadioGroup
				value={kind}
				onValueChange={(value) => {
					const parsed = calculationSchema.safeParse(value);

					if (parsed.success) view.setCalculation(column, parsed.data);
				}}
			>
				{#each options as option (option)}
					<DropdownMenu.RadioItem value={option}>
						{CALCULATION_LABELS[option]}
					</DropdownMenu.RadioItem>
				{/each}
			</DropdownMenu.RadioGroup>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
{/if}
