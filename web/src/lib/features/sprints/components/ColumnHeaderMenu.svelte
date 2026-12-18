<script lang="ts">
	import ArrowDownWideNarrowIcon from '@lucide/svelte/icons/arrow-down-wide-narrow';
	import ArrowUpNarrowWideIcon from '@lucide/svelte/icons/arrow-up-narrow-wide';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import EyeOffIcon from '@lucide/svelte/icons/eye-off';
	import XIcon from '@lucide/svelte/icons/x';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { cn } from '#lib/utils.js';
	import { COLUMN_LABELS, type ColumnId } from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// Owner note (per-column-options-description.png): every column has its own options.
	type Props = { column: ColumnId; view: SprintViewState; class?: string };
	let { column, view, class: className }: Props = $props();

	const sortedHere = $derived(view.sort?.column === column ? view.sort.direction : null);
	/** Sorting hidden points would give their order away. */
	const sortable = $derived(!(column === 'points' && view.pointsHidden));
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={cn(
			'group/column flex h-7 items-center gap-1 rounded-md px-1.5 text-left text-[12px] text-ink2 outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover data-[state=open]:text-ink',
			className
		)}
		aria-label={`${COLUMN_LABELS[column]} column options`}
	>
		<span class="truncate">{COLUMN_LABELS[column]}</span>
		{#if sortedHere === 'asc'}<ArrowUpNarrowWideIcon class="size-3 text-lava2" />{/if}
		{#if sortedHere === 'desc'}<ArrowDownWideNarrowIcon class="size-3 text-lava2" />{/if}
		<ChevronDownIcon
			class="size-3 opacity-0 group-hover/column:opacity-100 group-data-[state=open]/column:opacity-100"
		/>
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-52">
		<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
			{COLUMN_LABELS[column]}
		</DropdownMenu.Label>
		{#if sortable}
			<DropdownMenu.Item onSelect={() => view.setSort(column, 'asc')}>
				<ArrowUpNarrowWideIcon /> Sort ascending
			</DropdownMenu.Item>
			<DropdownMenu.Item onSelect={() => view.setSort(column, 'desc')}>
				<ArrowDownWideNarrowIcon /> Sort descending
			</DropdownMenu.Item>
		{/if}
		{#if sortedHere !== null}
			<DropdownMenu.Item onSelect={() => view.setSort(column, null)}>
				<XIcon /> Clear sort
			</DropdownMenu.Item>
		{/if}
		{#if column !== 'name' && column !== 'group'}
			<DropdownMenu.Separator />
			<DropdownMenu.Item onSelect={() => view.setHidden(column, true)}>
				<EyeOffIcon /> Hide column
			</DropdownMenu.Item>
		{/if}
	</DropdownMenu.Content>
</DropdownMenu.Root>
