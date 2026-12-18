<script lang="ts">
	import type { AssigneeResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import UserProfileTrigger from '#lib/features/people/UserProfileTrigger.svelte';
	import { cn } from '#lib/utils.js';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// The toolbar's people: overlapping avatars; the hovered one rises above its neighbours. Clicking one
	// opens their profile aside (which can filter the list to their tasks). "+N" lists the rest.
	type Props = { view: SprintViewState; people: readonly AssigneeResponse[]; max?: number };
	let { view, people, max = 4 }: Props = $props();

	const shown = $derived(people.slice(0, max));
	const rest = $derived(people.slice(max));
	const filtering = (userId: string) => view.assignees.includes(userId);
</script>

{#if people.length > 0}
	<div class="mx-1 flex items-center -space-x-1.5" role="group" aria-label="People in this view">
		{#each shown as person (person.user_id)}
			<UserProfileTrigger
				{person}
				class="relative transition-transform hover:z-10 hover:-translate-y-0.5 hover:scale-110 focus-visible:z-10"
			>
				<UserAvatar
					userId={person.user_id}
					name={person.display_name}
					class={cn(filtering(person.user_id) && 'ring-lava2')}
				/>
			</UserProfileTrigger>
		{/each}
		{#if rest.length > 0}
			<Popover.Root>
				<Popover.Trigger
					class="relative inline-flex size-5 cursor-pointer items-center justify-center rounded-full bg-hover text-[9px] font-semibold text-ink2 tnum ring-2 ring-panel transition-transform outline-none hover:z-10 hover:-translate-y-0.5 hover:scale-110 focus-visible:ring-ring"
					aria-label={`${String(rest.length)} more people`}
				>
					+{rest.length}
				</Popover.Trigger>
				<Popover.Content align="end" class="grid w-60 gap-0.5 p-1.5">
					{#each rest as person (person.user_id)}
						<UserProfileTrigger
							{person}
							class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px] text-ink hover:bg-hover"
						>
							<UserAvatar userId={person.user_id} name={person.display_name} />
							<span class="truncate">{person.display_name}</span>
						</UserProfileTrigger>
					{/each}
				</Popover.Content>
			</Popover.Root>
		{/if}
	</div>
{/if}
