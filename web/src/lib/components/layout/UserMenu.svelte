<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import KeyboardIcon from '@lucide/svelte/icons/keyboard';
	import LogOutIcon from '@lucide/svelte/icons/log-out';
	import SettingsIcon from '@lucide/svelte/icons/settings';
	import SmilePlusIcon from '@lucide/svelte/icons/smile-plus';
	import UserIcon from '@lucide/svelte/icons/user';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import Emoji from '#lib/features/chat/Emoji.svelte';
	import { getPresence } from '#lib/features/people/presence.svelte.js';
	import { getProfileAside } from '#lib/features/people/profile-aside.svelte.js';
	import SetStatusDialog from '#lib/features/people/SetStatusDialog.svelte';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { getShellState } from './shell-state.svelte.js';

	const user = getUserProvider();
	const shell = getShellState();
	let signingOut = $state(false);
	let statusOpen = $state(false);
	const presence = getPresence();
	const aside = getProfileAside();
	const mine = $derived(user.me === null ? null : (presence?.get(user.me.id) ?? null));

	async function logout(): Promise<void> {
		signingOut = true;
		try {
			await user.logout();
		} catch {
			// logout() always clears local state; a failed request still ends the session here.
		} finally {
			signingOut = false;
			await goto('/login?reason=logged_out', { refreshAll: true });
		}
	}
</script>

{#if user.me !== null}
	<DropdownMenu.Root>
		<DropdownMenu.Trigger
			class="flex items-center gap-1 rounded-md p-0.5 outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring"
			aria-label="Account menu"
		>
			<span class="relative inline-flex">
				<UserAvatar userId={user.me.id} name={user.me.display_name} size="sm" class="ring-0" />
				<span
					class="absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full bg-ok ring-2 ring-app"
					aria-hidden="true"
				></span>
			</span>
			<ChevronDownIcon class="size-3.5 text-ink3" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="end" class="w-64">
			<DropdownMenu.Label class="grid gap-2.5 font-normal">
				<Button
					variant="ghost"
					class="h-auto justify-start gap-2.5 p-0 text-left font-normal hover:bg-transparent"
					onclick={() => {
						if (user.me !== null)
							aside?.show({ user_id: user.me.id, display_name: user.me.display_name });
					}}
				>
					<span class="relative inline-flex">
						<UserAvatar
							userId={user.me.id}
							name={user.me.display_name}
							size="default"
							class="size-9 text-[13px] ring-0"
						/>
						<span
							class="absolute -right-0.5 -bottom-0.5 size-3 rounded-full bg-ok ring-2 ring-popover"
							aria-hidden="true"
						></span>
					</span>
					<span class="grid min-w-0">
						<span class="truncate text-[13.5px] font-semibold text-ink">
							{user.me.display_name}
						</span>
						<span class="truncate text-[12px] text-ink2">Online</span>
					</span>
				</Button>
				<Button
					variant="outline"
					class="h-8 w-full justify-start gap-2 bg-card2/50 px-2.5 text-[12.5px] font-normal text-ink3 hover:text-ink2"
					onclick={() => (statusOpen = true)}
				>
					{#if mine?.status}
						{#if mine.status.emoji}<Emoji glyph={mine.status.emoji} class="size-4" />{/if}
						<span class="truncate text-ink">{mine.status.text ?? ''}</span>
					{:else}
						<SmilePlusIcon class="size-4" /> Set status
					{/if}
				</Button>
			</DropdownMenu.Label>
			<DropdownMenu.Separator />
			<DropdownMenu.Item onSelect={() => void goto(resolve('/(protected)/dashboard'))}>
				<UserIcon /> My work
			</DropdownMenu.Item>
			<DropdownMenu.Item onSelect={() => void goto(resolve('/(protected)/settings/account'))}>
				<SettingsIcon /> My account
			</DropdownMenu.Item>
			<DropdownMenu.Item onSelect={() => (shell.paletteOpen = true)}>
				<KeyboardIcon /> Command palette <DropdownMenu.Shortcut>⌘K</DropdownMenu.Shortcut>
			</DropdownMenu.Item>
			<DropdownMenu.Separator />
			<DropdownMenu.Item disabled={signingOut} onSelect={logout}>
				<LogOutIcon />
				{signingOut ? 'Signing out…' : 'Sign out'}
			</DropdownMenu.Item>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<SetStatusDialog bind:open={statusOpen} />
{/if}
