<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import TagIcon from '@lucide/svelte/icons/tag';
	import UserRoundIcon from '@lucide/svelte/icons/user-round';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { runBulk } from '../../bulk-run';
	import { getTaskActions } from '../../task-actions.svelte';

	// Assignee and Tag pickers of the bulk bar (sprint-view-ticket-selected.png). Picking an entry every
	// selected task already has removes it from all; otherwise it is added to all.
	let { tasks }: { tasks: readonly TaskResponse[] } = $props();

	const actions = getTaskActions();
	const workspaceId = $derived(tasks[0]?.workspace_id ?? null);
	let peopleOpen = $state(false);
	let tagsOpen = $state(false);
	let query = $state('');

	const lists = $derived([...new Set(tasks.map((task) => task.group_id))]);
	// Only people in every selected task's list can be assigned to all of them.
	const members = $derived(
		(actions.members[lists[0] ?? ''] ?? []).filter((member) =>
			lists.every((listId) =>
				(actions.members[listId] ?? []).some((candidate) => candidate.user_id === member.user_id)
			)
		)
	);
	const tags = $derived(workspaceId === null ? [] : (actions.tags[workspaceId] ?? []));
	const match = (name: string) => name.toLowerCase().includes(query.trim().toLowerCase());
	const everyoneHas = (userId: string) =>
		tasks.every((task) => task.assignees.some((person) => person.user_id === userId));
	const everyTagged = (tagId: string) =>
		tasks.every((task) => task.tags.some((tag) => tag.id === tagId));
	const load = (work: Promise<void>) =>
		work.catch((error: unknown) =>
			toast.error(describeApiError(error, 'Could not load the list.'))
		);

	$effect(() => {
		if ((peopleOpen || tagsOpen) && workspaceId !== null) {
			query = '';
			void load(
				peopleOpen
					? Promise.all(lists.map((listId) => actions.loadMembers(listId))).then(() => undefined)
					: actions.loadTags(workspaceId)
			);
		}
	});

	function assign(member: { user_id: string; display_name: string }): void {
		const assigned = !everyoneHas(member.user_id);

		void runBulk(
			tasks,
			(task) => actions.setAssignee(task, member, assigned),
			assigned ? `assigned to ${member.display_name}` : 'unassigned'
		);
	}

	function tag(item: { id: string; name: string; color: string }): void {
		const add = !everyTagged(item.id);
		const targets = tasks.filter(
			(task) => task.tags.some((existing) => existing.id === item.id) !== add
		);

		void runBulk(
			targets,
			(task) => actions.toggleTag(task, item),
			add ? `tagged ${item.name}` : `untagged ${item.name}`
		);
	}

	const trigger =
		'flex size-7 items-center justify-center rounded-md text-ink2 hover:bg-hover hover:text-ink data-[state=open]:bg-hover';
	const input =
		'h-8 w-full rounded-md border border-lava bg-app px-2.5 text-[13px] text-ink outline-none placeholder:text-ink3';
</script>

<Popover.Root bind:open={peopleOpen}>
	<Popover.Trigger class={trigger} aria-label="Assignees">
		<UserRoundIcon class="size-4" />
	</Popover.Trigger>
	<Popover.Content side="top" class="w-64 p-0">
		<Command.Root shouldFilter={false} class="bg-transparent">
			<div class="p-1.5">
				<CommandPrimitive.Input bind:value={query} placeholder="Search people…" class={input} />
			</div>
			<Command.List class="max-h-64 px-1.5 pb-1.5">
				{#each members.filter((member) => match(member.display_name)) as member (member.user_id)}
					<Command.Item
						value={member.user_id}
						class="h-8 rounded-md px-2"
						onSelect={() => assign(member)}
					>
						<UserAvatar userId={member.user_id} name={member.display_name} />
						<span class="truncate text-[13px]">{member.display_name}</span>
						{#if everyoneHas(member.user_id)}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
					</Command.Item>
				{:else}
					<p class="px-2 py-3 text-[12px] text-ink3">No people found.</p>
				{/each}
			</Command.List>
		</Command.Root>
	</Popover.Content>
</Popover.Root>

<Popover.Root bind:open={tagsOpen}>
	<Popover.Trigger class={`${trigger} w-auto gap-1 px-2 text-[12.5px]`} aria-label="Tags">
		<TagIcon class="size-3.5" /> Tag
	</Popover.Trigger>
	<Popover.Content side="top" class="w-64 p-0">
		<Command.Root shouldFilter={false} class="bg-transparent">
			<div class="p-1.5">
				<CommandPrimitive.Input bind:value={query} placeholder="Search tags…" class={input} />
			</div>
			<Command.List class="max-h-64 px-1.5 pb-1.5">
				{#each tags.filter((item) => match(item.name)) as item (item.id)}
					<Command.Item value={item.id} class="h-8 rounded-md px-2" onSelect={() => tag(item)}>
						<span
							class="rounded px-1.5 py-px text-[12px]"
							style={`color: ${item.color}; background: color-mix(in oklch, ${item.color} 18%, transparent)`}
						>
							{item.name}
						</span>
						{#if everyTagged(item.id)}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
					</Command.Item>
				{:else}
					<p class="px-2 py-3 text-[12px] text-ink3">No tags found.</p>
				{/each}
			</Command.List>
		</Command.Root>
	</Popover.Content>
</Popover.Root>
