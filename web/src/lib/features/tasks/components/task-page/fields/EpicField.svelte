<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import type { EpicResponse, TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { saveThenRefresh } from '../save-then-refresh';
	import { FIELD_EMPTY, FIELD_TRIGGER, tint } from './field-classes';

	// The task's epic: one of the list's open epics, shown in its colour, or none.
	type Props = { task: TaskResponse; epics: readonly EpicResponse[]; disabled?: boolean };
	let { task, epics, disabled = false }: Props = $props();

	const app = getAppProvider();
	const current = $derived(epics.find((epic) => epic.id === task.epic_id) ?? null);

	function choose(epicId: string | null): void {
		if (epicId === task.epic_id) return;
		void saveThenRefresh(
			() => app.api.tasks.setEpic(task.id, { epic_id: epicId }),
			'Could not change the epic.'
		);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={FIELD_TRIGGER} aria-label="Epic" {disabled}>
		{#if current === null}
			<span class={FIELD_EMPTY}>Empty</span>
		{:else}
			<span
				class="truncate rounded px-1.5 py-0.5 text-[12px] font-medium"
				style={tint(current.color)}
			>
				{current.name}
			</span>
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-60">
		{#each epics as epic (epic.id)}
			<DropdownMenu.Item onSelect={() => choose(epic.id)}>
				<span class="size-2.5 shrink-0 rounded-sm" style={`background: ${epic.color}`}></span>
				<span class="truncate">{epic.name}</span>
				{#if epic.id === task.epic_id}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</DropdownMenu.Item>
		{:else}
			<DropdownMenu.Item disabled>This list has no epics</DropdownMenu.Item>
		{/each}
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => choose(null)} disabled={task.epic_id === null}>
			Remove epic
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
