<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import type { PageProps } from './$types';
	import { invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import SpaceFieldManager from '#lib/features/list-settings/SpaceFieldManager.svelte';
	import SpaceStatusManager from '#lib/features/list-settings/SpaceStatusManager.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const reload = () => invalidate('space:settings');
	const spaceHref = $derived(
		data.space.isTeam
			? resolve('/(protected)/spaces/[spaceId]/planning', { spaceId: data.space.id })
			: resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: data.space.id })
	);
	const lists = $derived(
		data.space.planningGroupId === null ||
			data.lists.some((list) => list.id === data.space.planningGroupId)
			? data.lists
			: [{ id: data.space.planningGroupId, name: 'Planning' }, ...data.lists]
	);
</script>

<svelte:head><title>{data.space.name} settings · Lava Up</title></svelte:head>

<div class="mx-auto flex w-full max-w-[880px] flex-col gap-6 px-4 pt-6 pb-16 sm:px-8">
	<header class="flex flex-col gap-1.5">
		<nav aria-label="Breadcrumb" class="flex items-center gap-1 text-[12.5px] text-ink3">
			<a class="hover:text-ink" href={spaceHref}>{data.space.name}</a>
			<ChevronRightIcon class="size-3" />
			<span class="text-ink2">Statuses and fields</span>
		</nav>
		<h1 class="text-[22px] font-semibold text-ink">Space settings</h1>
		<p class="text-[13px] text-ink3">
			Statuses and custom fields for every list in {data.space.name}. Adding or changing one here
			applies it to all {data.statuses.total_lists}
			{data.statuses.total_lists === 1 ? 'list' : 'lists'}; new lists start with these statuses.
		</p>
	</header>

	<SpaceStatusManager
		spaceId={data.space.id}
		workflow={data.statuses}
		canEdit={user.can('statuses.manage')}
		onChanged={reload}
	/>
	<SpaceFieldManager
		spaceId={data.space.id}
		space={data.fields}
		canEdit={user.can('statuses.manage')}
		onChanged={reload}
	/>

	<SettingsCard
		title="Lists"
		description="Archiving, deleting, reordering and the default status stay per list. Open a list to change those."
	>
		<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
			{#each lists as list (list.id)}
				<li>
					<a
						class="flex items-center gap-2 px-3 py-2 text-[13px] text-ink2 hover:bg-hover/50 hover:text-ink"
						href={resolve('/(protected)/spaces/[spaceId]/lists/[listId]/settings', {
							spaceId: data.space.id,
							listId: list.id
						})}
					>
						<ListTodoIcon class="size-3.5 text-ink3" />
						<span class="flex-1 truncate">{list.name}</span>
						<ChevronRightIcon class="size-3.5 text-ink3" />
					</a>
				</li>
			{:else}
				<li class="px-3 py-6 text-center text-[12.5px] text-ink3">No lists in this space yet.</li>
			{/each}
		</ul>
	</SettingsCard>
</div>
