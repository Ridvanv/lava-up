<script lang="ts">
	import { toast } from 'svelte-sonner';
	import type { TaskPriority, TaskResponse } from '@lavaup/sdk/rest';
	import { PRIORITY_LABELS, PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import { CELL_TRIGGER } from './cell-classes';

	let { task }: { task: TaskResponse } = $props();

	const actions = getTaskActions();
	const PRIORITIES: readonly (TaskPriority | null)[] = ['urgent', 'high', 'normal', 'low', null];

	function save(priority: TaskPriority | null): void {
		actions
			.setPriority(task, priority)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the priority.'))
			);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={CELL_TRIGGER} aria-label={`Priority of ${task.key}`}>
		<PriorityIcon priority={task.priority} />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-44">
		<DropdownMenu.RadioGroup value={task.priority ?? 'none'}>
			{#each PRIORITIES as priority (priority ?? 'none')}
				<DropdownMenu.RadioItem value={priority ?? 'none'} onSelect={() => save(priority)}>
					<PriorityIcon {priority} showLabel={false} />
					{priority === null ? 'No priority' : PRIORITY_LABELS[priority]}
				</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
