<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { COLUMN_LABELS, HIDEABLE_COLUMNS } from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	let { view }: { view: SprintViewState } = $props();
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex size-7 items-center justify-center rounded-md text-ink2 hover:bg-hover"
		aria-label="Show or hide columns"
	>
		<PlusIcon class="size-3.5" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-48">
		<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
			Columns
		</DropdownMenu.Label>
		{#each HIDEABLE_COLUMNS as column (column)}
			<DropdownMenu.CheckboxItem
				checked={view.isVisible(column)}
				onCheckedChange={(checked) => view.setHidden(column, !checked)}
			>
				{COLUMN_LABELS[column]}
			</DropdownMenu.CheckboxItem>
		{/each}
	</DropdownMenu.Content>
</DropdownMenu.Root>
