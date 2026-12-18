<script lang="ts">
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { AvatarStack, UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import AssigneeOptions from '../AssigneeOptions.svelte';

	// Assignees: multi-select of the list's members (only they can be assigned, backend rule).
	// Hovering an avatar shows a small × that unassigns that person (ClickUp).
	let { task }: { task: TaskResponse } = $props();

	const MAX_AVATARS = 3;

	const actions = getTaskActions();
	const shownPeople = $derived(task.assignees.slice(0, MAX_AVATARS));
	const hiddenCount = $derived(task.assignees.length - shownPeople.length);

	function unassign(member: { user_id: string; display_name: string }): void {
		actions
			.setAssignee(task, member, false)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the assignees.'))
			);
	}
</script>

<!-- The whole cell is the hover target: avatars and the empty-state "+" sit inside one outlined box. -->
<div
	class="group/cell mx-1 flex h-8 w-[calc(100%-0.5rem)] min-w-0 items-center rounded-md border border-transparent hover:border-line has-[[data-state=open]]:border-line"
>
	{#if task.assignees.length > 0}
		<span class="flex items-center -space-x-1.5 pl-1.5">
			{#each shownPeople as person (person.user_id)}
				<span class="group/person relative hover:z-10">
					<UserAvatar userId={person.user_id} name={person.display_name} />
					<Button
						variant="ghost"
						class="absolute -top-1 -right-1 size-3.5 min-w-0 cursor-pointer rounded-full border-0 bg-ink3 p-0 text-app opacity-0 group-hover/person:opacity-100 hover:bg-ink3 hover:text-app focus-visible:opacity-100 active:translate-y-0 dark:hover:bg-ink3"
						aria-label={`Unassign ${person.display_name} from ${task.key}`}
						onclick={() => unassign(person)}
					>
						<XIcon class="size-2.5" strokeWidth={3} />
					</Button>
				</span>
			{/each}
		</span>
	{/if}
	<Popover.Root>
		<Popover.Trigger
			class="flex h-full min-w-0 flex-1 cursor-pointer items-center justify-start rounded-md px-1.5 outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none"
			aria-label={`Assignees of ${task.key}`}
		>
			{#if task.assignees.length === 0}
				<AvatarStack people={[]} />
			{:else if hiddenCount > 0}
				<span
					class="inline-flex size-5 items-center justify-center rounded-full bg-hover text-[9px] font-semibold text-ink2 tnum"
				>
					+{hiddenCount}
				</span>
			{:else}
				<UserPlusIcon class="size-3.5 text-ink3 opacity-0 group-hover/cell:opacity-100" />
			{/if}
		</Popover.Trigger>
		<Popover.Content align="start" class="w-64 p-0">
			<AssigneeOptions {task} />
		</Popover.Content>
	</Popover.Root>
</div>
