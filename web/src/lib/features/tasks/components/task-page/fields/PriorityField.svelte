<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import { toast } from 'svelte-sonner';
	import type { TaskPriority, TaskResponse } from '@lavaup/sdk/rest';
	import { PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const actions = getTaskActions();
	const PRIORITIES: readonly TaskPriority[] = ['urgent', 'high', 'normal', 'low'];

	function save(priority: TaskPriority | null): void {
		actions
			.setPriority(task, priority)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the priority.'))
			);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={FIELD_TRIGGER} aria-label="Priority" {disabled}>
		{#if task.priority === null}
			<span class={FIELD_EMPTY}>Empty</span>
		{:else}
			<PriorityIcon priority={task.priority} />
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-44">
		{#each PRIORITIES as priority (priority)}
			<DropdownMenu.Item onSelect={() => save(priority)}>
				<PriorityIcon {priority} />
				{#if task.priority === priority}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</DropdownMenu.Item>
		{/each}
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => save(null)} disabled={task.priority === null}>
			Clear
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
