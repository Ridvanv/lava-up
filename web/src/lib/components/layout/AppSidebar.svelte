<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import InboxIcon from '@lucide/svelte/icons/inbox';
	import PanelLeftCloseIcon from '@lucide/svelte/icons/panel-left-close';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import StarIcon from '@lucide/svelte/icons/star';
	import UserIcon from '@lucide/svelte/icons/user';
	import CustomizeSidebar from './CustomizeSidebar.svelte';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { spaceNameError } from '#lib/features/workspaces/create-space.js';
	import { locateSprint, type SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getNotificationCenter } from '#lib/features/notifications/notification-center.svelte.js';
	import { badgeCount } from '#lib/features/notifications/notification-format.js';
	import { filterSpaces, favoriteSprints } from './sidebar-filter';
	import { getShellState } from './shell-state.svelte.js';
	import SidebarCreateInput from './SidebarCreateInput.svelte';
	import SidebarCreateMenu from './SidebarCreateMenu.svelte';
	import SidebarSpace from './SidebarSpace.svelte';
	import SidebarTeam from './SidebarTeam.svelte';

	let { spaces }: { spaces: readonly SpaceNode[] } = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const shell = getShellState();
	let filter = $state('');
	// Open/closed per node, in memory in v1 (Q2). Spaces start open; folders and lists start
	// closed (owner direction 2026-11-28), except the path to the sprint being viewed.
	let openState = $state<Record<string, boolean>>({});
	const team = $derived(spaces.find((space) => space.isTeam) ?? null);
	const others = $derived(spaces.filter((space) => !space.isTeam));
	const visible = $derived(filterSpaces(others, filter));
	const favorites = $derived(favoriteSprints(spaces, shell.favorites));
	const isOpen = (id: string, byDefault: boolean) => openState[id] ?? byDefault;
	const toggle = (id: string, byDefault: boolean) =>
		(openState = { ...openState, [id]: !isOpen(id, byDefault) });

	async function createSpace(name: string): Promise<void> {
		await app.api.workspaces.createWorkspaces({ name });
		toast.success(`${name} created`);
	}

	$effect(() => {
		const sprintId = page.params['sprintId'];

		if (sprintId === undefined) return;
		const found = locateSprint(spaces, sprintId);

		if (found === null) return;
		const path = [found.space.id, found.folder?.id, found.list.id].filter(
			(id): id is string => id !== undefined
		);

		untrack(() => {
			const next = { ...openState };

			for (const id of path) next[id] ??= true;
			openState = next;
		});
	});
	const row = 'flex h-8 items-center gap-2 rounded-md px-2 text-[13.5px] text-ink hover:bg-hover';
	const section = 'mt-4 px-5 text-[11px] font-semibold tracking-[0.04em] text-ink2 uppercase';
	const notifications = getNotificationCenter();
	const sections = $derived(shell.sidebarSections);
</script>

<aside
	class="hidden w-72.5 shrink-0 flex-col border-r border-line2 bg-side lg:flex"
	aria-label="Sidebar"
>
	<div class="px-3 pt-4 pb-2">
		<div class="flex items-center gap-1.5">
			<h2 class="flex-1 px-1 text-[17px] font-semibold text-ink">Home</h2>
			<SidebarCreateMenu />
			<Button
				variant="ghost"
				class="flex size-7 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover hover:text-ink"
				aria-label="Collapse sidebar ([)"
				title="Collapse sidebar ( [ )"
				onclick={() => (shell.sidebarOpen = false)}
			>
				<PanelLeftCloseIcon class="size-4" />
			</Button>
		</div>
		<label
			class="mt-3 flex h-8 items-center gap-2 rounded-lg border border-line bg-app px-2.5 text-ink3"
		>
			<SearchIcon class="size-3.5" />
			<span class="sr-only">Filter spaces and lists</span>
			<input
				bind:value={filter}
				placeholder="Filter spaces & lists"
				class="w-full bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
			/>
		</label>
	</div>
	<div class="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
		<nav class="flex flex-col gap-0.5 pl-5" aria-label="Personal">
			{#if sections.inbox}
				<a
					href={resolve('/(protected)/notifications')}
					class={cn(row, page.url.pathname === '/notifications' && 'bg-hover text-ink')}
				>
					<InboxIcon class="size-4" /> Inbox
					{#if sections.counts && notifications.unread > 0}
						<span
							class="ml-auto rounded-full bg-lava/20 px-1.5 text-[11px] font-medium text-lava2 tnum"
						>
							{badgeCount(notifications.unread)}
						</span>
					{/if}
				</a>
			{/if}
			{#if sections.myWork}
				<a
					href={resolve('/(protected)/dashboard')}
					class={cn(row, page.url.pathname === '/dashboard' && 'bg-hover text-ink')}
				>
					<UserIcon class="size-4" /> My Work
				</a>
			{/if}
		</nav>
		{#if sections.favorites && favorites.length > 0}
			<div class={section}>Favorites</div>
			<ul class="mt-1">
				{#each favorites as sprint (sprint.id)}
					<li>
						<a
							href={resolve('/(protected)/sprints/[sprintId]', { sprintId: sprint.id })}
							class={cn(row, 'pl-7')}
						>
							<span class="truncate">{sprint.name}</span><StarIcon
								class="ml-auto size-3.5 fill-warn text-warn"
							/>
						</a>
					</li>
				{/each}
			</ul>
		{/if}
		{#if sections.team}<SidebarTeam {team} {isOpen} {toggle} />{/if}
		<div class={cn(section, 'flex items-center justify-between')}>
			Spaces
			<Button
				variant="ghost"
				size="icon-xs"
				class="text-ink3 hover:bg-line hover:text-ink"
				aria-label="New space"
				title={user.can('workspaces.manage')
					? 'New space'
					: 'You need the workspaces.manage permission'}
				disabled={!user.can('workspaces.manage')}
				onclick={() => (shell.creatingSpace = true)}
			>
				<PlusIcon />
			</Button>
		</div>
		<ul class="mt-1">
			{#if shell.creatingSpace}
				<li>
					<SidebarCreateInput
						label="Space name"
						style="padding-left: 8px"
						validate={spaceNameError}
						onCreate={createSpace}
						failure="Could not create the space."
						onClose={() => (shell.creatingSpace = false)}
					/>
				</li>
			{/if}
			{#each visible as space, index (space.id)}
				<SidebarSpace {space} {index} {isOpen} {toggle} />
			{:else}
				<li class="px-2 py-1.5 text-[12.5px] text-ink3">
					{others.length === 0 ? 'You are not in any space yet.' : 'Nothing matches.'}
				</li>
			{/each}
		</ul>
	</div>
	<div class="border-t border-line2 p-3">
		<CustomizeSidebar />
	</div>
</aside>
