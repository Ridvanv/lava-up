<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import UserRoundIcon from '@lucide/svelte/icons/user-round';
	import UsersIcon from '@lucide/svelte/icons/users';
	import UsersRoundIcon from '@lucide/svelte/icons/users-round';
	import XIcon from '@lucide/svelte/icons/x';
	import type { Role, TeamResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { SvelteMap } from 'svelte/reactivity';
	import { page } from '$app/state';
	import { AvatarStack, UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import TeamBadge from '#lib/features/teams/TeamBadge.svelte';
	import TeamSheet from '#lib/features/teams/TeamSheet.svelte';
	import { filterTeams, peopleCount } from '#lib/features/teams/teams.js';
	import { getWorkspaceProfile } from '#lib/features/settings/workspace-profile.svelte.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const profile = getWorkspaceProfile();
	const canManage = $derived(user.can('groups.manage'));

	// Teams change in place (sheet saves), and reseed when the page data reloads.
	let teams = $state<TeamResponse[]>(untrack(() => data.teams));
	$effect(() => {
		const next = data.teams;

		untrack(() => (teams = next));
	});

	const tab = $derived(
		page.url.searchParams.get('tab') === 'people' && data.seesPeople ? 'people' : 'teams'
	);
	// `?q=` comes from a profile card's "Open in People".
	let query = $state(untrack(() => page.url.searchParams.get('q') ?? ''));
	let sheetOpen = $state(false);
	let editingId = $state<string | null>(null);
	const editing = $derived(teams.find((team) => team.id === editingId) ?? null);

	const shownTeams = $derived(filterTeams(teams, query));
	const teamsOf = $derived.by(() => {
		const byUser = new SvelteMap<string, TeamResponse[]>();

		for (const team of teams)
			for (const member of team.members)
				byUser.set(member.user_id, [...(byUser.get(member.user_id) ?? []), team]);

		return byUser;
	});
	const shownPeople = $derived.by(() => {
		const search = query.trim().toLowerCase();

		return data.people.filter(
			(person) =>
				search === '' ||
				person.display_name.toLowerCase().includes(search) ||
				person.email.toLowerCase().includes(search) ||
				(teamsOf.get(person.id) ?? []).some((team) => team.name.toLowerCase().includes(search))
		);
	});

	const roles: Record<Role, string> = {
		admin: 'Admin',
		project_manager: 'Project manager',
		product_owner: 'Product owner',
		developer: 'Developer'
	};

	function openTeam(id: string | null): void {
		editingId = id;
		sheetOpen = true;
	}

	function saved(team: TeamResponse): void {
		const exists = teams.some((item) => item.id === team.id);

		teams = (
			exists ? teams.map((item) => (item.id === team.id ? team : item)) : [...teams, team]
		).sort((left, right) => left.name.localeCompare(right.name));
		editingId = team.id;
	}

	const views = $derived([
		{ id: 'teams', label: 'Teams', href: '?', icon: UsersRoundIcon, count: teams.length },
		...(data.seesPeople
			? [
					{
						id: 'people',
						label: 'People',
						href: '?tab=people',
						icon: UserRoundIcon,
						count: data.people.length
					}
				]
			: [])
	]);
</script>

<svelte:head><title>People & Teams — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex min-h-12 shrink-0 items-center gap-3 px-6 pt-3">
		<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
			<span class="truncate text-ink2">{profile.name}</span>
			<span class="text-ink3">/</span>
			<UsersIcon class="size-4 text-lava2" />
			<h1 class="text-[15px] font-semibold text-ink" aria-current="page">People & Teams</h1>
		</nav>
	</header>

	<nav
		aria-label="Views"
		class="mt-1 flex items-center gap-1 overflow-x-auto border-b border-line2 px-6"
	>
		{#each views as item (item.id)}
			{@const active = item.id === tab}
			<a
				href={item.href}
				aria-current={active ? 'page' : undefined}
				class={cn(
					'flex h-10 shrink-0 items-center gap-1.5 px-2.5 text-[13.5px]',
					active
						? 'font-medium text-ink shadow-[inset_0_-2px_0_var(--color-lava2)]'
						: 'text-ink2 hover:text-ink'
				)}
			>
				<span
					class={cn('flex items-center gap-1.5 rounded-md px-1.5 py-1', active && 'bg-lava/15')}
				>
					<item.icon class="size-4 text-lava2" />
					{item.label}
					<span class="text-[12px] text-ink3 tnum">{item.count}</span>
				</span>
			</a>
		{/each}
		<div class="ml-auto flex items-center gap-2 py-1.5">
			<label
				class="flex h-7 w-60 items-center gap-2 rounded-md border border-line bg-app px-2.5 text-ink3 focus-within:border-lava2/60"
			>
				<SearchIcon class="size-3.5 shrink-0" />
				<span class="sr-only">{tab === 'teams' ? 'Search teams' : 'Search people'}</span>
				<input
					bind:value={query}
					placeholder={tab === 'teams' ? 'Search teams or people' : 'Search people or teams'}
					class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
					onkeydown={(event) => {
						if (event.key === 'Escape') query = '';
					}}
				/>
				{#if query !== ''}
					<Button
						variant="ghost"
						size="icon-sm"
						class="-mr-1 size-5 shrink-0 rounded text-ink3 hover:bg-hover hover:text-ink"
						aria-label="Clear search"
						onclick={() => (query = '')}
					>
						<XIcon class="size-3.5" />
					</Button>
				{/if}
			</label>
			{#if canManage}
				<Button size="sm" onclick={() => openTeam(null)}><PlusIcon /> New team</Button>
			{/if}
		</div>
	</nav>

	<div class="min-h-0 flex-1 overflow-y-auto px-6 py-5 pb-24">
		{#if tab === 'teams'}
			{#if teams.length === 0}
				<div class="mx-auto mt-16 grid max-w-sm justify-items-center gap-3 text-center">
					<span class="flex size-12 items-center justify-center rounded-xl bg-lava/15 text-lava2">
						<UsersRoundIcon class="size-6" />
					</span>
					<h2 class="text-[15px] font-semibold text-ink">Create your first team</h2>
					<p class="text-[13px] text-ink2">
						Group people into teams like Frontend or Design, then add a whole team to a list in one
						go. People who join the team later get access automatically.
					</p>
					{#if canManage}
						<Button size="sm" onclick={() => openTeam(null)}><PlusIcon /> New team</Button>
					{/if}
				</div>
			{:else}
				<div class="grid grid-cols-[repeat(auto-fill,minmax(260px,1fr))] gap-3">
					{#each shownTeams as team (team.id)}
						<Button
							variant="ghost"
							class="group grid h-auto items-stretch justify-stretch gap-3 rounded-xl border border-line bg-panel p-4 text-left font-normal whitespace-normal transition-colors hover:border-lava2/50 hover:bg-hover/40 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
							onclick={() => openTeam(team.id)}
						>
							<div class="flex items-center gap-3">
								<TeamBadge name={team.name} color={team.color} size="lg" />
								<div class="min-w-0">
									<div class="truncate text-[14px] font-semibold text-ink">{team.name}</div>
									<div class="text-[12px] text-ink3">{peopleCount(team.members.length)}</div>
								</div>
							</div>
							<p class="line-clamp-2 min-h-[2lh] text-[12.5px] text-ink2">
								{team.description ?? 'No description'}
							</p>
							<div class="flex items-center justify-between border-t border-line2 pt-3">
								<AvatarStack people={team.members} max={5} size="sm" />
								<span class="text-[12px] text-ink3">
									{team.list_count === 0
										? 'Not on a list'
										: `On ${String(team.list_count)} ${team.list_count === 1 ? 'list' : 'lists'}`}
								</span>
							</div>
						</Button>
					{/each}
					{#if canManage && query.trim() === ''}
						<Button
							variant="ghost"
							class="flex h-auto min-h-[168px] flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-line text-[13px] font-normal text-ink3 transition-colors hover:border-lava2/60 hover:text-lava2"
							onclick={() => openTeam(null)}
						>
							<PlusIcon class="size-5" /> New team
						</Button>
					{/if}
				</div>
				{#if shownTeams.length === 0}
					<p class="py-10 text-center text-[12.5px] text-ink3">No team matches “{query}”.</p>
				{/if}
			{/if}
		{:else}
			<div class="overflow-hidden rounded-xl border border-line">
				<div
					class="grid grid-cols-[minmax(240px,2fr)_150px_minmax(200px,2fr)] items-center border-b border-line2 bg-card2 px-4 py-2 text-[12px] font-medium text-ink3"
				>
					<span>Name</span>
					<span>Role</span>
					<span>Teams</span>
				</div>
				{#each shownPeople as person (person.id)}
					<div
						class="grid grid-cols-[minmax(240px,2fr)_150px_minmax(200px,2fr)] items-center border-b border-line2 px-4 py-2 last:border-b-0 hover:bg-hover/40"
					>
						<div class="flex min-w-0 items-center gap-2.5">
							<UserAvatar userId={person.id} name={person.display_name} />
							<div class="min-w-0">
								<div class="flex items-center gap-1.5 truncate text-[13px] text-ink">
									{person.display_name}
									{#if person.status === 'invited'}
										<span class="rounded bg-warn/15 px-1.5 text-[10.5px] font-medium text-warn">
											Invited
										</span>
									{/if}
								</div>
								<div class="truncate text-[11.5px] text-ink3">{person.email}</div>
							</div>
						</div>
						<span class="text-[12.5px] text-ink2">{roles[person.role]}</span>
						<div class="flex flex-wrap items-center gap-1.5">
							{#each teamsOf.get(person.id) ?? [] as team (team.id)}
								<Button
									variant="ghost"
									class="flex h-6 items-center gap-1.5 rounded-md border border-line bg-app pr-2 pl-0.5 text-[12px] font-normal text-ink2 hover:border-lava2/50 hover:text-ink"
									onclick={() => openTeam(team.id)}
								>
									<TeamBadge name={team.name} color={team.color} size="sm" />
									{team.name}
								</Button>
							{:else}
								<span class="text-[12px] text-ink3">No team</span>
							{/each}
						</div>
					</div>
				{:else}
					<p class="px-4 py-8 text-center text-[12.5px] text-ink3">No people match “{query}”.</p>
				{/each}
			</div>
		{/if}
	</div>
</div>

<TeamSheet
	bind:open={sheetOpen}
	team={editing}
	people={data.people}
	{canManage}
	onSaved={saved}
	onDeleted={(id) => (teams = teams.filter((team) => team.id !== id))}
/>
