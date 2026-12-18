<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import type { PageProps } from './$types';
	import { invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import FieldManager from '#lib/features/list-settings/FieldManager.svelte';
	import StatusManager from '#lib/features/list-settings/StatusManager.svelte';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const reload = () => invalidate('list:settings');
	// The team space has no backlog: its lists live in Planning.
	const spaceHref = $derived(
		data.space.isTeam
			? resolve('/(protected)/spaces/[spaceId]/planning', { spaceId: data.space.id })
			: resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: data.space.id })
	);
</script>

<svelte:head><title>{data.list.name} settings · Lava Up</title></svelte:head>

<div class="mx-auto flex w-full max-w-[880px] flex-col gap-6 px-4 pt-6 pb-16 sm:px-8">
	<header class="flex flex-col gap-1.5">
		<nav aria-label="Breadcrumb" class="flex items-center gap-1 text-[12.5px] text-ink3">
			<a class="hover:text-ink" href={spaceHref}>
				{data.space.name}
			</a>
			<ChevronRightIcon class="size-3" />
			<span class="flex items-center gap-1 text-ink2">
				<ListTodoIcon class="size-3.5" />
				{data.list.name}
			</span>
		</nav>
		<h1 class="text-[22px] font-semibold text-ink">List settings</h1>
		<p class="text-[13px] text-ink3">
			Statuses and custom fields for {data.list.name} ({data.list.key}). Changes apply to every task
			in the list.
		</p>
	</header>

	{#key data.list.id}
		<StatusManager
			listId={data.list.id}
			statuses={data.statuses}
			archived={data.archivedStatuses}
			canEdit={user.can('statuses.manage')}
			onChanged={reload}
		/>
		<FieldManager
			listId={data.list.id}
			spaceId={data.space.id}
			fields={data.fields}
			archived={data.archivedFields}
			canEdit={user.can('statuses.manage')}
			canSetVisibility={user.can('workspaces.manage')}
			onChanged={reload}
		/>
	{/key}
</div>
