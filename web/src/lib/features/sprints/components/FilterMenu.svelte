<script lang="ts">
	import FilterIcon from '@lucide/svelte/icons/list-filter';
	import type { AssigneeResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getTaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { NO_EPIC } from '../sprint-list';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// Quick filters (the insight cards use the same state), the people and the epics to filter by.
	type Props = {
		view: SprintViewState;
		people: readonly AssigneeResponse[];
		/** The lists the view's tasks belong to: their epics are offered. */
		listIds: readonly string[];
	};
	let { view, people, listIds }: Props = $props();

	const actions = getTaskActions();
	const epics = $derived(listIds.flatMap((id) => actions.epics[id] ?? []));
	const active = $derived(
		view.filter !== 'all' || view.assignees.length > 0 || view.epics.length > 0
	);

	$effect(() => {
		for (const id of listIds) actions.loadEpics(id).catch(() => undefined);
	});
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon-sm"
				class="text-ink2 aria-expanded:bg-hover aria-pressed:bg-lava/15 aria-pressed:text-lava2"
				aria-label="Filter tasks"
				aria-pressed={active}
			>
				<FilterIcon />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-56">
		<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
			Show
		</DropdownMenu.Label>
		<DropdownMenu.RadioGroup value={view.filter}>
			<DropdownMenu.RadioItem value="all" onSelect={() => (view.filter = 'all')}>
				All tasks
			</DropdownMenu.RadioItem>
			<DropdownMenu.RadioItem value="unassigned" onSelect={() => (view.filter = 'unassigned')}>
				Unassigned
			</DropdownMenu.RadioItem>
			<DropdownMenu.RadioItem value="unestimated" onSelect={() => (view.filter = 'unestimated')}>
				Missing sprint points
			</DropdownMenu.RadioItem>
		</DropdownMenu.RadioGroup>
		{#if people.length > 0}
			<DropdownMenu.Separator />
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Assignee
			</DropdownMenu.Label>
			{#each people as person (person.user_id)}
				<DropdownMenu.CheckboxItem
					checked={view.assignees.includes(person.user_id)}
					onCheckedChange={() => view.toggleAssignee(person.user_id)}
				>
					{person.display_name}
				</DropdownMenu.CheckboxItem>
			{/each}
		{/if}
		{#if epics.length > 0}
			<DropdownMenu.Separator />
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Epic
			</DropdownMenu.Label>
			{#each epics as epic (epic.id)}
				<DropdownMenu.CheckboxItem
					checked={view.epics.includes(epic.id)}
					onCheckedChange={() => view.toggleEpic(epic.id)}
				>
					<span class="size-2.5 shrink-0 rounded-sm" style={`background: ${epic.color}`}></span>
					<span class="truncate">{epic.name}</span>
				</DropdownMenu.CheckboxItem>
			{/each}
			<DropdownMenu.CheckboxItem
				checked={view.epics.includes(NO_EPIC)}
				onCheckedChange={() => view.toggleEpic(NO_EPIC)}
			>
				No epic
			</DropdownMenu.CheckboxItem>
		{/if}
		<DropdownMenu.Separator />
		<DropdownMenu.Item disabled={!active} onSelect={() => view.clearFilters()}>
			Clear filters
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
