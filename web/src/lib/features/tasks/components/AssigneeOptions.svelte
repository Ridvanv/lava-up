<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// The assignee picker's body (search + the list's members, ✓ on assigned ones), shared by the Assignee
	// column and the task page. Rendered inside a Popover.Content, so it mounts when the picker opens.
	let { task }: { task: TaskResponse } = $props();

	const actions = getTaskActions();
	let query = $state('');

	const members = $derived(actions.members[task.group_id] ?? []);
	const shown = $derived(
		members.filter((member) =>
			member.display_name.toLowerCase().includes(query.trim().toLowerCase())
		)
	);
	const isAssigned = (userId: string) => task.assignees.some((person) => person.user_id === userId);

	$effect(() => {
		actions
			.loadMembers(task.group_id, true)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not load the people of this list.'))
			);
	});

	function toggle(member: { user_id: string; display_name: string }): void {
		actions
			.setAssignee(task, member, !isAssigned(member.user_id))
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the assignees.'))
			);
	}
</script>

<Command.Root shouldFilter={false} class="bg-transparent">
	<div class="p-1.5">
		<CommandPrimitive.Input
			bind:value={query}
			placeholder="Search people…"
			class="h-8 w-full rounded-md border border-lava bg-app px-2.5 text-[13px] text-ink outline-none placeholder:text-ink3"
		/>
	</div>
	<Command.List class="max-h-64 px-1.5 pb-1.5">
		{#each shown as member (member.user_id)}
			<Command.Item
				value={member.user_id}
				class="h-8 rounded-md px-2"
				onSelect={() => toggle(member)}
			>
				<UserAvatar userId={member.user_id} name={member.display_name} />
				<span class="truncate text-[13px]">{member.display_name}</span>
				{#if isAssigned(member.user_id)}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</Command.Item>
		{:else}
			<p class="px-2 py-3 text-[12px] text-ink3">
				No members found. Add people to this list first.
			</p>
		{/each}
	</Command.List>
</Command.Root>
