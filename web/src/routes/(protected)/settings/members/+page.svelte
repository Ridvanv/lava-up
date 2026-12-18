<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import SearchIcon from '@lucide/svelte/icons/search';
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import UsersIcon from '@lucide/svelte/icons/users';
	import type { UserResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import type { PageProps } from './$types';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import InviteDialog from '#lib/features/settings/InviteDialog.svelte';
	import MemberActions from '#lib/features/settings/MemberActions.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import {
		filterMembers,
		joinedOn,
		ROLE_LABELS,
		STATUS_LABELS,
		statusCounts,
		type StatusFilter
	} from '#lib/features/settings/members.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const canManage = $derived(user.can('users.manage'));
	const myId = $derived(user.me?.id ?? null);

	let members = $state<UserResponse[]>(untrack(() => data.members));
	$effect(() => {
		const next = data.members;

		untrack(() => (members = next));
	});

	let query = $state('');
	let status = $state<StatusFilter>('all');
	let inviting = $state(untrack(() => page.url.searchParams.get('invite') === '1'));

	// "Invite members" in the switcher opens the dialog once; drop the flag from the URL.
	$effect(() => {
		if (!inviting && page.url.searchParams.has('invite'))
			void goto('/settings/members', { replace: true });
	});

	const counts = $derived(statusCounts(members));
	const shown = $derived(filterMembers(members, query, status));
	const taken = $derived(members.map((member) => member.email.toLowerCase()));
	const tabs: { id: StatusFilter; label: string }[] = [
		{ id: 'all', label: 'All' },
		{ id: 'active', label: 'Active' },
		{ id: 'invited', label: 'Invited' },
		{ id: 'deactivated', label: 'Deactivated' }
	];

	function changed(updated: UserResponse): void {
		members = members.map((member) => (member.id === updated.id ? updated : member));
	}
</script>

<SettingsPage
	title="Members"
	description="Everyone in the workspace. Invite people by email: they set a password from the link and join with the role you pick."
>
	{#snippet actions()}
		{#if canManage}
			<Button class="gap-1.5" onclick={() => (inviting = true)}>
				<UserPlusIcon class="size-4" /> Invite people
			</Button>
		{/if}
	{/snippet}

	<div class="flex flex-col gap-3 sm:flex-row sm:items-center">
		<div class="flex w-fit gap-0.5 overflow-x-auto rounded-lg bg-card2 p-0.5" role="tablist">
			{#each tabs as tab (tab.id)}
				<Button
					variant="ghost"
					size="sm"
					role="tab"
					aria-selected={status === tab.id}
					onclick={() => (status = tab.id)}
					class={cn(
						'h-7 gap-1.5 rounded-md px-2.5 text-[12.5px] text-ink2',
						status === tab.id && 'bg-panel text-ink shadow-sm hover:bg-panel'
					)}
				>
					{tab.label}
					<span class="text-ink3 tnum">{counts[tab.id]}</span>
				</Button>
			{/each}
		</div>
		<label
			class="flex h-8 items-center gap-2 rounded-lg border border-line bg-panel px-2.5 sm:ml-auto sm:w-64"
		>
			<SearchIcon class="size-3.5 text-ink3" />
			<input
				bind:value={query}
				placeholder="Search name, email or role"
				class="min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
			/>
		</label>
	</div>

	<Card.Root class="gap-0 overflow-hidden bg-panel py-0 ring-line">
		<div
			class="hidden grid-cols-[minmax(0,1fr)_150px_110px_110px_40px] gap-4 border-b border-line2 bg-card2/40 px-4 py-2 text-[11.5px] font-medium tracking-wide text-ink3 uppercase md:grid"
		>
			<span>Member</span><span>Role</span><span>Status</span><span>Joined</span><span></span>
		</div>
		{#each shown as member (member.id)}
			<div
				class={cn(
					'flex flex-col gap-2 border-b border-line2 px-4 py-3 last:border-b-0 md:grid md:grid-cols-[minmax(0,1fr)_150px_110px_110px_40px] md:items-center md:gap-4',
					member.status === 'deactivated' && 'opacity-60'
				)}
			>
				<div class="flex min-w-0 items-center gap-3">
					<UserAvatar userId={member.id} name={member.display_name} size="default" />
					<div class="min-w-0 flex-1">
						<p class="flex items-center gap-1.5 truncate text-[13.5px] font-medium text-ink">
							{member.display_name}
							{#if member.id === myId}
								<span class="rounded bg-card2 px-1.5 py-px text-[10.5px] font-medium text-ink3">
									You
								</span>
							{/if}
						</p>
						<p class="truncate text-[12px] text-ink3">{member.email}</p>
					</div>
					<div class="md:hidden">
						{#if canManage && member.id !== myId}
							<MemberActions {member} onChanged={changed} />
						{/if}
					</div>
				</div>
				<div class="flex flex-wrap items-center gap-2 pl-10 md:contents">
					<span class="text-[13px] text-ink2">{ROLE_LABELS[member.role]}</span>
					<span>
						<span
							class={cn(
								'inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11.5px] font-medium',
								member.status === 'active' &&
									'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400',
								member.status === 'invited' && 'bg-amber-500/10 text-amber-700 dark:text-amber-400',
								member.status === 'deactivated' && 'bg-card2 text-ink3'
							)}
						>
							<span class="size-1.5 rounded-full bg-current"></span>
							{STATUS_LABELS[member.status]}
						</span>
					</span>
					<span class="text-[12.5px] text-ink3 tnum">{joinedOn(member.created_at)}</span>
				</div>
				<div class="hidden justify-end md:flex">
					{#if canManage && member.id !== myId}
						<MemberActions {member} onChanged={changed} />
					{/if}
				</div>
			</div>
		{:else}
			<div class="flex flex-col items-center gap-2 px-6 py-14 text-center">
				<UsersIcon class="size-6 text-ink3" />
				<p class="text-[13.5px] font-medium text-ink">No members match</p>
				<p class="text-[12.5px] text-ink3">Try another search or status.</p>
			</div>
		{/each}
	</Card.Root>
</SettingsPage>

{#if canManage}
	<InviteDialog
		bind:open={inviting}
		spaces={data.spaces}
		{taken}
		onInvited={(invited: UserResponse[]) => (members = [...members, ...invited])}
	/>
{/if}
