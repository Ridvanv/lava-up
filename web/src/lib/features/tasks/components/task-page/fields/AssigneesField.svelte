<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import AssigneeOptions from '../../AssigneeOptions.svelte';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// Assignees as avatars (one person also shows the name, as in ClickUp). Hover an avatar for × to unassign;
	// the field (or "+") opens the same people picker as the Assignee column.
	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const actions = getTaskActions();
	const single = $derived(task.assignees.length === 1 ? task.assignees[0] : undefined);

	function unassign(person: { user_id: string; display_name: string }): void {
		actions
			.setAssignee(task, person, false)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the assignees.'))
			);
	}
</script>

<div class="group/field flex min-w-0 items-center gap-1">
	{#if task.assignees.length > 0}
		<span class="flex flex-wrap items-center gap-1 pl-1">
			{#each task.assignees as person (person.user_id)}
				<span class="group/person relative flex items-center gap-1.5">
					<UserAvatar userId={person.user_id} name={person.display_name} size="sm" />
					{#if single !== undefined}
						<span class="truncate text-[13px] text-ink">{person.display_name}</span>
					{/if}
					{#if !disabled}
						<Button
							variant="ghost"
							class="absolute -top-1 left-4 size-3.5 min-w-0 rounded-full border-0 bg-ink3 p-0 text-app opacity-0 group-hover/person:opacity-100 hover:bg-ink3 hover:text-app focus-visible:opacity-100 active:translate-y-0 dark:hover:bg-ink3"
							aria-label={`Unassign ${person.display_name}`}
							onclick={() => unassign(person)}
						>
							<XIcon class="size-2.5" strokeWidth={3} />
						</Button>
					{/if}
				</span>
			{/each}
		</span>
	{/if}
	<Popover.Root>
		<Popover.Trigger
			class={cn(
				FIELD_TRIGGER,
				task.assignees.length > 0 &&
					'size-7 justify-center rounded-full border border-dashed border-line px-0 text-ink3 opacity-0 group-hover/field:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100'
			)}
			aria-label="Add assignees"
			{disabled}
		>
			{#if task.assignees.length === 0}
				<span class={FIELD_EMPTY}>Empty</span>
			{:else}
				<PlusIcon class="size-3.5" />
			{/if}
		</Popover.Trigger>
		<Popover.Content align="start" class="w-64 p-0">
			<AssigneeOptions {task} />
		</Popover.Content>
	</Popover.Root>
</div>
