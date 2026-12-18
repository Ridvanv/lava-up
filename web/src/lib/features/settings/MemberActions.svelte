<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import LogOutIcon from '@lucide/svelte/icons/log-out';
	import MailIcon from '@lucide/svelte/icons/mail';
	import ShieldIcon from '@lucide/svelte/icons/shield';
	import ShieldOffIcon from '@lucide/svelte/icons/shield-off';
	import UserCheckIcon from '@lucide/svelte/icons/user-check';
	import UserXIcon from '@lucide/svelte/icons/user-x';
	import type { Role, UserResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { ROLE_LABELS, ROLES } from './members';

	type Props = { member: UserResponse; onChanged: (member: UserResponse) => void };
	let { member, onChanged }: Props = $props();

	const api = getAppProvider().api;

	type Confirm = 'deactivate' | 'sessions' | 'two_factor';
	let confirming = $state<Confirm | null>(null);
	let busy = $state(false);

	const confirmations: Record<
		Confirm,
		{ title: string; body: string; action: string; destructive: boolean }
	> = $derived({
		deactivate: {
			title: `Deactivate ${member.display_name}?`,
			body: 'They are signed out everywhere and can no longer log in. Their tasks, comments and history stay. You can reactivate them later.',
			action: 'Deactivate',
			destructive: true
		},
		sessions: {
			title: `Sign ${member.display_name} out everywhere?`,
			body: 'Every browser and device they are logged in on is signed out. They can log in again with their password.',
			action: 'Sign out everywhere',
			destructive: false
		},
		two_factor: {
			title: `Reset two-factor sign-in for ${member.display_name}?`,
			body: 'Their authenticator is removed, so they log in with their password alone until they set it up again. Use this when someone lost their device.',
			action: 'Reset two-factor',
			destructive: true
		}
	});

	async function run<T>(work: () => Promise<T>, success: string): Promise<T | null> {
		busy = true;
		try {
			const result = await work();

			toast.success(success);

			return result;
		} catch (error) {
			toast.error(describeApiError(error, 'That did not work. Try again.'));

			return null;
		} finally {
			busy = false;
		}
	}

	async function changeRole(role: string): Promise<void> {
		const next = ROLES.find((item) => item === role);

		if (next === undefined || next === member.role) return;
		const updated = await run(
			() => api.users.changeRole(member.id, { role: next satisfies Role }),
			`${member.display_name} is now ${ROLE_LABELS[next].toLowerCase()}`
		);

		if (updated !== null) onChanged(updated);
	}

	async function confirm(): Promise<void> {
		const kind = confirming;

		if (kind === null) return;
		if (kind === 'deactivate') {
			const updated = await run(
				() => api.users.deactivate(member.id),
				`${member.display_name} was deactivated`
			);

			if (updated !== null) onChanged(updated);
		} else if (kind === 'sessions') {
			await run(() => api.users.revokeSessions(member.id), 'Signed out everywhere');
		} else {
			await run(() => api.users.resetTwoFactor(member.id), 'Two-factor sign-in was reset');
		}
		confirming = null;
	}

	async function reactivate(): Promise<void> {
		const updated = await run(
			() => api.users.reactivate(member.id),
			`${member.display_name} can log in again`
		);

		if (updated !== null) onChanged(updated);
	}

	async function resend(): Promise<void> {
		await run(() => api.users.resendInvitation(member.id), `Invitation resent to ${member.email}`);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon-sm"
				aria-label="Actions for {member.display_name}"
				disabled={busy}
			>
				{#if busy}<Spinner />{:else}<EllipsisIcon />{/if}
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-60">
		{#if member.status !== 'deactivated'}
			<DropdownMenu.Sub>
				<DropdownMenu.SubTrigger>
					<ShieldIcon /> Change role
				</DropdownMenu.SubTrigger>
				<DropdownMenu.SubContent class="w-48">
					<DropdownMenu.RadioGroup value={member.role} onValueChange={changeRole}>
						{#each ROLES as role (role)}
							<DropdownMenu.RadioItem value={role}>{ROLE_LABELS[role]}</DropdownMenu.RadioItem>
						{/each}
					</DropdownMenu.RadioGroup>
				</DropdownMenu.SubContent>
			</DropdownMenu.Sub>
		{/if}
		{#if member.status === 'invited'}
			<DropdownMenu.Item onSelect={resend}><MailIcon /> Resend invitation</DropdownMenu.Item>
		{/if}
		{#if member.status === 'active'}
			<DropdownMenu.Item onSelect={() => (confirming = 'sessions')}>
				<LogOutIcon /> Sign out everywhere
			</DropdownMenu.Item>
			<DropdownMenu.Item onSelect={() => (confirming = 'two_factor')}>
				<ShieldOffIcon /> Reset two-factor
			</DropdownMenu.Item>
		{/if}
		<DropdownMenu.Separator />
		{#if member.status === 'deactivated'}
			<DropdownMenu.Item onSelect={reactivate}><UserCheckIcon /> Reactivate</DropdownMenu.Item>
		{:else}
			<DropdownMenu.Item variant="destructive" onSelect={() => (confirming = 'deactivate')}>
				<UserXIcon />
				{member.status === 'invited' ? 'Revoke invitation' : 'Deactivate'}
			</DropdownMenu.Item>
		{/if}
	</DropdownMenu.Content>
</DropdownMenu.Root>

<Dialog.Root open={confirming !== null} onOpenChange={(open) => !open && (confirming = null)}>
	<Dialog.Content class="sm:max-w-[440px]">
		{#if confirming !== null}
			{@const copy = confirmations[confirming]}
			<Dialog.Header>
				<Dialog.Title>{copy.title}</Dialog.Title>
				<Dialog.Description>{copy.body}</Dialog.Description>
			</Dialog.Header>
			<Dialog.Footer>
				<Button variant="ghost" onclick={() => (confirming = null)}>Cancel</Button>
				<Button
					variant={copy.destructive ? 'destructive' : 'default'}
					disabled={busy}
					onclick={confirm}
				>
					{#if busy}<Spinner />{/if}
					{copy.action}
				</Button>
			</Dialog.Footer>
		{/if}
	</Dialog.Content>
</Dialog.Root>
