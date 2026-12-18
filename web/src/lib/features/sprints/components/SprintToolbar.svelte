<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import MountainIcon from '@lucide/svelte/icons/mountain';
	import NotebookPenIcon from '@lucide/svelte/icons/notebook-pen';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { AssigneeResponse, StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import type { CreateKind } from '#lib/features/tasks/create/create-draft.js';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import ShowSubtasksButton from './ShowSubtasksButton.svelte';
	import ViewControls from './ViewControls.svelte';

	type Props = {
		view: SprintViewState;
		people: readonly AssigneeResponse[];
		statuses: readonly StatusResponse[];
		tasks: readonly TaskResponse[];
		onAddTask: () => void;
		/** Opens the create dialog: a task with details, or an epic. */
		onCreate: (kind: CreateKind) => void;
	};
	let { view, people, statuses, tasks, onAddTask, onCreate }: Props = $props();

	// The List groups tasks by status: those are its groups, and the "+" create options list them.
	const activeStatuses = $derived(statuses.filter((status) => status.archived_at === null));
	const groupIds = $derived(activeStatuses.map((status) => status.id));
	const listIds = $derived([...new Set(statuses.map((status) => status.group_id))]);

	/** "New task" in a status: open its inline row, unfolding the group first so the row shows. */
	function addInStatus(status: StatusResponse): void {
		if (view.isCollapsed(status.id)) view.toggleCollapsed(status.id);
		view.addingIn = status.id;
	}
</script>

<!-- Toolbar: the sprint List groups by status, so the chip is a label, not a picker. -->
<div class="flex flex-wrap items-center gap-1 px-6 pt-3">
	<span
		class="flex h-8 items-center gap-1.5 rounded-md bg-lava/15 px-2.5 text-[13px] font-medium text-lava2"
		title="Tasks are grouped by status"
	>
		<LayersIcon class="size-4" /> Status
	</span>
	<ShowSubtasksButton {tasks} />

	<div class="ml-auto flex items-center gap-1">
		<ViewControls {view} {people} {groupIds} {listIds} searchLabel="Search this sprint" />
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
					<DropdownMenu.Item onSelect={() => onCreate('task')}>
						<NotebookPenIcon class="size-3.5" /> Task with details…
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => onCreate('epic')}>
						<MountainIcon class="size-3.5" /> Epic…
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
						New task in
					</DropdownMenu.Label>
					{#each activeStatuses as status (status.id)}
						<DropdownMenu.Item onSelect={() => addInStatus(status)}>
							<span class="size-2.5 rounded-full" style={`background: ${status.color}`}></span>
							{status.name}
						</DropdownMenu.Item>
					{/each}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</div>
</div>
