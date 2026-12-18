<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import { CELL_TRIGGER } from './cell-classes';

	// The Epic column: the task's epic as a chip in the epic's colour; the menu picks another of the list's
	// open epics or removes it. Subtasks follow their parent's epic, so their cell is empty.
	let { task }: { task: TaskResponse } = $props();

	const actions = getTaskActions();
	const epics = $derived(actions.epics[task.group_id] ?? []);
	const current = $derived(epics.find((epic) => epic.id === task.epic_id) ?? null);
	const chip = (color: string) =>
		`color: ${color}; background: color-mix(in oklch, ${color} 18%, transparent)`;

	$effect(() => {
		if (task.parent_task_id === null) actions.loadEpics(task.group_id).catch(() => undefined);
	});

	function save(epicId: string | null): void {
		actions
			.setEpic(task, epicId)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the epic.'))
			);
	}
</script>

{#if task.parent_task_id === null}
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class={CELL_TRIGGER} aria-label={`Epic of ${task.key}`}>
			{#if current !== null}
				<span
					class="truncate rounded px-1.5 py-0.5 text-[11.5px] font-medium"
					style={chip(current.color)}
				>
					{current.name}
				</span>
			{:else}
				<span class="text-ink3">–</span>
			{/if}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="w-60">
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Epic
			</DropdownMenu.Label>
			{#each epics as epic (epic.id)}
				<DropdownMenu.Item onSelect={() => save(epic.id)}>
					<span class="size-2.5 shrink-0 rounded-sm" style={`background: ${epic.color}`}></span>
					<span class="truncate">{epic.name}</span>
					{#if epic.id === task.epic_id}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
				</DropdownMenu.Item>
			{:else}
				<DropdownMenu.Item disabled>This list has no epics</DropdownMenu.Item>
			{/each}
			<DropdownMenu.Separator />
			<DropdownMenu.Item onSelect={() => save(null)} disabled={task.epic_id === null}>
				Remove epic
			</DropdownMenu.Item>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
{:else}
	<span class="px-2.5 text-ink3">–</span>
{/if}
