<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import BellRingIcon from '@lucide/svelte/icons/bell-ring';
	import CloudIcon from '@lucide/svelte/icons/cloud';
	import FolderPlusIcon from '@lucide/svelte/icons/folder-plus';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import MailIcon from '@lucide/svelte/icons/mail';
	import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
	import ShieldIcon from '@lucide/svelte/icons/shield';
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import UsersRoundIcon from '@lucide/svelte/icons/users-round';
	import type { PageProps } from './$types';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import WorkspaceTile from '#lib/features/settings/WorkspaceTile.svelte';
	import { getWorkspaceProfile } from '#lib/features/settings/workspace-profile.svelte.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const profile = getWorkspaceProfile();
	const lists = $derived(
		data.spaces.reduce(
			(total, space) =>
				total +
				space.lists.length +
				space.folders.reduce((sum, folder) => sum + folder.lists.length, 0),
			0
		)
	);
	const stats = $derived([
		{ label: 'Spaces', value: data.spaces.length, href: '/settings/spaces' },
		{ label: 'Lists', value: lists, href: '/settings/spaces' },
		{ label: 'Teams', value: data.teams, href: '/settings/teams' },
		...(data.people === null
			? []
			: [
					{ label: 'Active members', value: data.people.active, href: '/settings/members' },
					{ label: 'Pending invites', value: data.people.invited, href: '/settings/members' }
				])
	]);
	const actions = $derived(
		[
			{
				icon: UserPlusIcon,
				label: 'Invite people',
				hint: 'Send invitations with a role.',
				href: '/settings/members?invite=1',
				show: user.can('users.manage')
			},
			{
				icon: FolderPlusIcon,
				label: 'Create a space',
				hint: 'Start from a team template.',
				href: '/settings/spaces?new=1',
				show: user.can('workspaces.manage')
			},
			{
				icon: UsersRoundIcon,
				label: 'Organise teams',
				hint: 'Grant lists to whole teams.',
				href: '/settings/teams',
				show: user.can('groups.manage')
			}
		].filter((action) => action.show)
	);
	const integrations = $derived(
		data.integrations === null
			? []
			: [
					{ icon: GitBranchIcon, label: 'GitHub', on: data.integrations.github },
					{ icon: CloudIcon, label: 'OneDrive backups', on: data.integrations.onedrive },
					{ icon: BellRingIcon, label: 'Push notifications (FCM)', on: data.integrations.push },
					{ icon: MailIcon, label: 'Email', on: data.integrations.email }
				]
	);
</script>

<SettingsPage title="Overview" description="Your workspace at a glance, and where to change it.">
	<Card.Root class="flex-row flex-wrap items-center gap-4 border-line bg-panel px-5 py-5 ring-line">
		<WorkspaceTile name={profile.name} color={profile.color} size="lg" />
		<div class="min-w-0 flex-1">
			<h2 class="truncate text-[18px] font-semibold text-ink">{profile.name}</h2>
			<p class="text-[12.5px] text-ink3">
				You are {user.me?.role.replaceAll('_', ' ') ?? 'a member'} ·
				{data.people?.admins ?? '—'} admin{data.people?.admins === 1 ? '' : 's'}
			</p>
		</div>
		<Button variant="outline" size="sm" href="/settings/general">Edit profile</Button>
	</Card.Root>

	<div class="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
		{#each stats as stat (stat.label)}
			<a
				href={stat.href}
				class="group rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-ring"
			>
				<Card.Root
					size="sm"
					class="gap-0.5 border-line bg-panel px-4 ring-line transition-colors group-hover:ring-lava/50"
				>
					<Card.Title class="text-[22px] font-semibold text-ink tnum">{stat.value}</Card.Title>
					<Card.Description class="text-[12px] text-ink3">{stat.label}</Card.Description>
				</Card.Root>
			</a>
		{/each}
	</div>

	{#if actions.length > 0}
		<div class="grid gap-3 sm:grid-cols-3">
			{#each actions as action (action.label)}
				<a
					href={action.href}
					class="group rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-ring"
				>
					<Card.Root
						class="flex-row items-center gap-3 bg-panel px-4 py-3.5 ring-line transition-colors group-hover:bg-lava/5 group-hover:ring-lava/50"
					>
						<span class="flex size-9 items-center justify-center rounded-lg bg-lava/10 text-lava2">
							<action.icon class="size-4.5" />
						</span>
						<span class="min-w-0 flex-1">
							<span class="block text-[13.5px] font-semibold text-ink">{action.label}</span>
							<span class="block text-[12px] text-ink3">{action.hint}</span>
						</span>
						<ArrowRightIcon
							class="size-4 text-ink3 transition-transform group-hover:translate-x-0.5"
						/>
					</Card.Root>
				</a>
			{/each}
		</div>
	{/if}

	<div class="grid gap-4 md:grid-cols-2">
		{#if integrations.length > 0}
			<SettingsCard title="Integrations">
				{#snippet aside()}
					<Button variant="ghost" size="sm" href="/settings/integrations">Manage</Button>
				{/snippet}
				<ul class="flex flex-col gap-2.5">
					{#each integrations as item (item.label)}
						<li class="flex items-center gap-2.5 text-[13px]">
							<item.icon class="size-4 text-ink3" />
							<span class="flex-1 text-ink">{item.label}</span>
							<Badge variant={item.on ? 'default' : 'secondary'}>
								{item.on ? 'Connected' : 'Not set up'}
							</Badge>
						</li>
					{/each}
				</ul>
			</SettingsCard>
		{/if}
		<SettingsCard title="Your security">
			{#snippet aside()}
				<Button variant="ghost" size="sm" href="/settings/account">My account</Button>
			{/snippet}
			<div class="flex items-center gap-3">
				{#if user.me?.two_factor_enabled}
					<ShieldCheckIcon class="size-5 text-ok" />
				{:else}
					<ShieldIcon class="size-5 text-warn" />
				{/if}
				<div>
					<p class={cn('text-[13.5px] font-medium text-ink')}>
						Two-factor sign-in is {user.me?.two_factor_enabled ? 'on' : 'off'}
					</p>
					<p class="text-[12px] text-ink3">
						{user.me?.two_factor_enabled
							? 'Your account asks for a code at every sign-in.'
							: 'Admins should protect their account with an authenticator app.'}
					</p>
				</div>
			</div>
		</SettingsCard>
	</div>
</SettingsPage>
