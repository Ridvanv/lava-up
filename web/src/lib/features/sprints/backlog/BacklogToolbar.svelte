<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import MountainIcon from '@lucide/svelte/icons/mountain';
	import NotebookPenIcon from '@lucide/svelte/icons/notebook-pen';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { AssigneeResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import type { CreateKind } from '#lib/features/tasks/create/create-draft.js';
	import ShowSubtasksButton from '../components/ShowSubtasksButton.svelte';
	import ViewControls from '../components/ViewControls.svelte';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import { groupByLabel, type GroupBy } from './grouping';

	type Props = {
		view: SprintViewState;
		groupBy: GroupBy;
		groupIds: readonly string[];
		fieldNames: readonly string[];
		people: readonly AssigneeResponse[];
		tasks: readonly TaskResponse[];
		onGroupBy: (next: GroupBy) => void;
		onAddTask: () => void;
		/** Opens the create dialog: a task with details, or an epic. */
		onCreate: (kind: CreateKind) => void;
	};
	let {
		view,
		groupBy,
		groupIds,
		fieldNames,
		people,
		tasks,
		onGroupBy,
		onAddTask,
		onCreate
	}: Props = $props();

	const BASIC: readonly GroupBy[] = [
		{ kind: 'list' },
		{ kind: 'status' },
		{ kind: 'priority' },
		{ kind: 'assignee' },
		{ kind: 'epic' }
	];
	const listIds = $derived([...new Set(tasks.map((task) => task.group_id))]);
	const key = (by: GroupBy) => (by.kind === 'field' ? `field:${by.name}` : by.kind);
</script>

<div class="flex flex-wrap items-center gap-1 border-b border-line2 px-6 py-2">
	<!-- ClickUp's group-by chip ("Backlog status"): any built-in field or a dropdown custom field. -->
	<DropdownMenu.Root>
		<DropdownMenu.Trigger
			class="flex h-7 items-center gap-1.5 rounded-md bg-lava/15 px-2.5 text-[12.5px] font-medium text-lava2 hover:bg-lava/20"
		>
			<LayersIcon class="size-3.5" />{groupByLabel(groupBy)}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="w-56">
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Group by
			</DropdownMenu.Label>
			<DropdownMenu.RadioGroup value={key(groupBy)}>
				{#each BASIC as option (key(option))}
					<DropdownMenu.RadioItem value={key(option)} onSelect={() => onGroupBy(option)}>
						{groupByLabel(option)}
					</DropdownMenu.RadioItem>
				{/each}
				{#if fieldNames.length > 0}
					<DropdownMenu.Separator />
					<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
						Custom fields
					</DropdownMenu.Label>
					{#each fieldNames as name (name)}
						<DropdownMenu.RadioItem
							value={`field:${name}`}
							onSelect={() => onGroupBy({ kind: 'field', name })}
						>
							{name}
						</DropdownMenu.RadioItem>
					{/each}
				{/if}
			</DropdownMenu.RadioGroup>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<ShowSubtasksButton {tasks} />

	<div class="ml-auto flex items-center gap-1">
		<ViewControls {view} {people} {groupIds} {listIds} searchLabel="Search backlog" />
		<!-- "+ Task" is the quick way (a title in a new row); the menu has the detailed ways. -->
		<div class="ml-1 flex" data-slot="button-group">
			<Button size="sm" class="rounded-r-none" onclick={onAddTask}><PlusIcon /> Task</Button>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button
							{...props}
							size="icon-sm"
							class="rounded-l-none border-l border-white/15"
							aria-label="More create options"
						>
							<ChevronDownIcon />
						</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-56">
					<DropdownMenu.Item onSelect={onAddTask}>
						<PlusIcon class="size-3.5" /> Quick task
						<span class="ml-auto text-[11px] text-ink3">title only</span>
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => onCreate('task')}>
						<NotebookPenIcon class="size-3.5" /> Task with details…
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => onCreate('epic')}>
						<MountainIcon class="size-3.5" /> Epic…
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</div>
</div>
