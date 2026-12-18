<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import type { UserAvatarSize } from '#lib/components/custom/user-avatar/user-avatar-variants.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import Emoji from '#lib/features/chat/Emoji.svelte';
	import { cn } from '#lib/utils.js';
	import { getPresence } from './presence.svelte';
	import { getProfileAside } from './profile-aside.svelte';
	import { lastSeen, statusLine } from './profile-text';

	// An avatar with the person's online dot and status emoji; the tooltip says who, whether they
	// are online and their status. Clicking opens their profile (inside the app shell).
	type Props = {
		userId: string;
		name: string;
		size?: UserAvatarSize;
		class?: string;
		/** Draw the status emoji on the avatar's corner. */
		badge?: boolean;
		interactive?: boolean;
	};
	let { userId, name, size, class: className, badge = false, interactive = true }: Props = $props();

	const presence = getPresence();
	const aside = getProfileAside();
	const person = $derived(presence?.get(userId) ?? null);
	const line = $derived(statusLine(person));
	const dot = $derived(
		size === 'xs' || size === undefined ? 'size-2 ring-[1.5px]' : 'size-2.5 ring-2'
	);
</script>

<Tooltip.Root>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			{#if interactive && aside !== null}
				<Button
					{...props}
					variant="ghost"
					class="relative h-auto shrink-0 rounded-full p-0 hover:bg-transparent"
					aria-label={`Open ${name}'s profile`}
					onclick={() => aside.show({ user_id: userId, display_name: name })}
				>
					{@render face()}
				</Button>
			{:else}
				<span {...props} class="relative inline-flex shrink-0">{@render face()}</span>
			{/if}
		{/snippet}
	</Tooltip.Trigger>
	<Tooltip.Content side="top" class="max-w-64">
		<p class="font-semibold">{name}</p>
		<p class="opacity-80">
			{person?.online ? 'Online' : lastSeen(person?.last_seen_at ?? null)}
		</p>
		{#if line !== null && person?.status}
			<p class="mt-1 flex items-center gap-1.5">
				{#if person.status.emoji}<Emoji glyph={person.status.emoji} class="size-4" />{/if}
				<span>{line}</span>
			</p>
		{/if}
	</Tooltip.Content>
</Tooltip.Root>

{#snippet face()}
	<UserAvatar {userId} {name} {size} class={cn('ring-0', className)} title="" />
	{#if person?.online}
		<span
			class={cn('absolute -right-0.5 -bottom-0.5 rounded-full bg-ok ring-panel', dot)}
			aria-hidden="true"
		></span>
	{/if}
	{#if badge && person?.status?.emoji}
		<span
			class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-panel"
			aria-hidden="true"
		>
			<Emoji glyph={person.status.emoji} class="size-3.5" />
		</span>
	{/if}
{/snippet}
