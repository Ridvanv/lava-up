<script lang="ts">
	import ArrowUpDownIcon from '@lucide/svelte/icons/arrow-up-down';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import {
		COLUMN_LABELS,
		SORTABLE_COLUMNS,
		type ColumnId,
		type SortDirection
	} from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// The same sort as a column header click, for any visible column; "Clear sort" goes back to position order.
	type Props = { view: SprintViewState };
	let { view }: Props = $props();

	const sortable = $derived(
		SORTABLE_COLUMNS.filter(
			(column) => view.isVisible(column) && !(column === 'points' && view.pointsHidden)
		)
	);
	const choice = (column: ColumnId, direction: SortDirection) => `${column}:${direction}`;
	const current = $derived(view.sort === null ? '' : choice(view.sort.column, view.sort.direction));
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon-sm"
				class="text-ink2 aria-expanded:bg-hover aria-pressed:bg-lava/15 aria-pressed:text-lava2"
				aria-label="Sort tasks"
				aria-pressed={view.sort !== null}
			>
				<ArrowUpDownIcon />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-56">
		<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
			Sort by
		</DropdownMenu.Label>
		<DropdownMenu.RadioGroup value={current}>
			{#each sortable as column (column)}
				<DropdownMenu.RadioItem
					value={choice(column, 'asc')}
					onSelect={() => view.setSort(column, 'asc')}
				>
					{COLUMN_LABELS[column]} ↑
				</DropdownMenu.RadioItem>
				<DropdownMenu.RadioItem
					value={choice(column, 'desc')}
					onSelect={() => view.setSort(column, 'desc')}
				>
					{COLUMN_LABELS[column]} ↓
				</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
		<DropdownMenu.Separator />
		<DropdownMenu.Item disabled={view.sort === null} onSelect={() => (view.sort = null)}>
			Clear sort
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
