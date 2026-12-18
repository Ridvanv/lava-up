<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import PlugIcon from '@lucide/svelte/icons/plug';
	import SettingsIcon from '@lucide/svelte/icons/settings';
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import UsersIcon from '@lucide/svelte/icons/users';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { goto } from '$app/navigation';
	import WorkspaceTile from '#lib/features/settings/WorkspaceTile.svelte';
	import { getWorkspaceProfile } from '#lib/features/settings/workspace-profile.svelte.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	// The instance menu (13.1 "Lava Up Workspace" switcher), ClickUp-style.
	const user = getUserProvider();
	const profile = getWorkspaceProfile();
	const can = (permission: Parameters<typeof user.can>[0]) => user.can(permission);
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex min-w-0 items-center gap-2 rounded-md py-1 pr-1.5 pl-0.5 text-[14px] font-semibold text-ink outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover"
	>
		<WorkspaceTile name={profile.name} color={profile.color} />
		<span class="truncate">{profile.name}</span>
		<ChevronDownIcon class="size-3.5 shrink-0 text-ink3" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-64">
		<div class="flex items-center gap-2.5 px-2 py-2">
			<WorkspaceTile name={profile.name} color={profile.color} size="md" />
			<div class="min-w-0">
				<p class="truncate text-[13.5px] font-semibold text-ink">{profile.name}</p>
				<p class="text-[12px] text-ink3">Your workspace</p>
			</div>
		</div>
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => void goto('/settings/overview')}>
			<SettingsIcon />
			Workspace settings
		</DropdownMenu.Item>
		{#if can('users.manage')}
			<DropdownMenu.Item onSelect={() => void goto('/settings/members?invite=1')}>
				<UserPlusIcon />
				Invite members
			</DropdownMenu.Item>
			<DropdownMenu.Item onSelect={() => void goto('/settings/integrations')}>
				<PlugIcon />
				Integrations
			</DropdownMenu.Item>
		{/if}
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => void goto('/people')}>
			<UsersIcon />
			People & Teams
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
