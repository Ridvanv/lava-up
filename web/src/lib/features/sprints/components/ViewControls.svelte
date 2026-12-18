<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import Columns3Icon from '@lucide/svelte/icons/columns-3';
	import SearchIcon from '@lucide/svelte/icons/search';
	import SlidersIcon from '@lucide/svelte/icons/sliders-horizontal';
	import XIcon from '@lucide/svelte/icons/x';
	import type { AssigneeResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { COLUMN_LABELS, HIDEABLE_COLUMNS } from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import FilterMenu from './FilterMenu.svelte';
	import PeopleFilterStack from './PeopleFilterStack.svelte';
	import SortMenu from './SortMenu.svelte';

	// The toolbar's right-hand controls, shared by the sprint List and the backlog.
	type Props = {
		view: SprintViewState;
		people: readonly AssigneeResponse[];
		/** Ids of the groups on screen (statuses or backlog groups): what "Collapse all groups" folds. */
		groupIds: readonly string[];
		searchLabel: string;
		/** The lists the tasks on screen belong to (for the epic filter). */
		listIds: readonly string[];
	};
	let { view, people, groupIds, searchLabel, listIds }: Props = $props();

	let searching = $state(false);
	const icon = 'text-ink2 aria-pressed:bg-lava/15 aria-pressed:text-lava2';
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex size-7 items-center justify-center rounded-md text-ink2 hover:bg-hover"
		aria-label="Columns"
	>
		<Columns3Icon class="size-4" />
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
<FilterMenu {view} {people} {listIds} />
<SortMenu {view} />
<Button
	variant="ghost"
	size="icon-sm"
	class={icon}
	aria-pressed={view.showCompleted}
	aria-label={view.showCompleted ? 'Hide completed tasks' : 'Show completed tasks'}
	onclick={() => (view.showCompleted = !view.showCompleted)}
>
	<CircleCheckIcon />
</Button>
<PeopleFilterStack {view} {people} />
{#if searching}
	<label class="flex h-7 items-center gap-1.5 rounded-md border border-line bg-app px-2 text-ink3">
		<SearchIcon class="size-3.5" />
		<span class="sr-only">{searchLabel}</span>
		<!-- svelte-ignore a11y_autofocus -->
		<input
			bind:value={view.query}
			autofocus
			placeholder={searchLabel}
			class="w-40 bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
			onkeydown={(event) => {
				if (event.key === 'Escape') {
					view.query = '';
					searching = false;
				}
			}}
		/>
		<Button
			variant="ghost"
			class="h-auto justify-start font-normal"
			aria-label="Close search"
			onclick={() => ((view.query = ''), (searching = false))}
		>
			<XIcon class="size-3.5" />
		</Button>
	</label>
{:else}
	<Button
		variant="ghost"
		size="icon-sm"
		class={icon}
		aria-label={searchLabel}
		onclick={() => (searching = true)}
	>
		<SearchIcon />
	</Button>
{/if}
<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button {...props} variant="ghost" size="icon-sm" class={icon} aria-label="View settings">
				<SlidersIcon />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-56">
		<DropdownMenu.CheckboxItem
			checked={view.showCompleted}
			onCheckedChange={() => (view.showCompleted = !view.showCompleted)}
		>
			Show completed tasks
		</DropdownMenu.CheckboxItem>
		<DropdownMenu.Separator />
		<DropdownMenu.Item disabled={groupIds.length === 0} onSelect={() => view.collapseAll(groupIds)}>
			Collapse all groups
		</DropdownMenu.Item>
		<DropdownMenu.Item disabled={view.collapsed.length === 0} onSelect={() => view.expandAll()}>
			Expand all groups
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
