<script lang="ts">
	import BellIcon from '@lucide/svelte/icons/bell';
	import BellOffIcon from '@lucide/svelte/icons/bell-off';
	import CheckCheckIcon from '@lucide/svelte/icons/check-check';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { cn } from '#lib/utils.js';
	import NotificationItem from './NotificationItem.svelte';
	import { getNotificationCenter } from './notification-center.svelte';
	import { badgeCount } from './notification-format';

	const SHOWN = 12;

	const center = getNotificationCenter();
	let open = $state(false);
	let tab = $state<'unread' | 'all'>('all');

	const list = $derived(
		(tab === 'unread' ? center.items.filter((item) => item.read_at === null) : center.items).slice(
			0,
			SHOWN
		)
	);
	const tabs = [
		{ id: 'all', label: 'All' },
		{ id: 'unread', label: 'Unread' }
	] as const;
</script>

<Popover.Root bind:open>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon-sm"
				class={cn('relative text-ink2', open && 'bg-hover text-ink')}
				aria-label={center.unread > 0 ? `Notifications, ${center.unread} unread` : 'Notifications'}
			>
				<BellIcon />
				{#if center.unread > 0}
					<span
						class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-bad px-1 text-[9.5px] leading-none font-semibold text-white tnum ring-2 ring-side"
						aria-hidden="true"
					>
						{badgeCount(center.unread)}
					</span>
				{/if}
			</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content
		align="end"
		sideOffset={8}
		class="flex max-h-[min(560px,calc(100dvh-80px))] w-[min(400px,calc(100vw-16px))] flex-col gap-0 overflow-hidden p-0"
	>
		<header class="flex items-center gap-2 border-b border-line2 px-4 pt-3.5 pb-3">
			<h2 class="text-[14px] font-semibold text-ink">Notifications</h2>
			{#if center.unread > 0}
				<span class="rounded-full bg-lava/15 px-1.5 py-0.5 text-[11px] font-medium text-lava2 tnum">
					{center.unread} new
				</span>
			{/if}
			<Button
				variant="ghost"
				size="sm"
				class="ml-auto h-7 gap-1.5 px-2 text-[12px] text-ink2"
				disabled={center.unread === 0}
				onclick={() => void center.markAllRead()}
			>
				<CheckCheckIcon class="size-3.5" /> Mark all read
			</Button>
		</header>
		<div class="flex gap-1 px-3 pt-2.5 pb-1" role="tablist" aria-label="Show">
			{#each tabs as item (item.id)}
				<Button
					variant="ghost"
					size="sm"
					role="tab"
					aria-selected={tab === item.id}
					class={cn(
						'h-7 rounded-md px-2.5 text-[12.5px] font-medium text-ink2',
						tab === item.id && 'bg-hover text-ink'
					)}
					onclick={() => (tab = item.id)}
				>
					{item.label}
					{#if item.id === 'unread' && center.unread > 0}
						<span class="text-ink3 tnum">{center.unread}</span>
					{/if}
				</Button>
			{/each}
		</div>
		<div class="min-h-0 flex-1 overflow-y-auto px-1.5 pt-1 pb-1.5">
			{#if !center.loaded}
				<div class="flex flex-col gap-3 p-3" aria-label="Loading notifications">
					{#each Array.from({ length: 4 }, (_, index) => index) as index (index)}
						<div class="flex gap-3">
							<Skeleton class="size-7 rounded-full" />
							<div class="flex flex-1 flex-col gap-1.5">
								<Skeleton class="h-3.5 w-4/5" />
								<Skeleton class="h-3 w-12" />
							</div>
						</div>
					{/each}
				</div>
			{:else if center.failed}
				<div class="flex flex-col items-center gap-3 px-6 py-10 text-center">
					<p class="text-[13px] text-ink2">Notifications could not be loaded.</p>
					<Button variant="outline" size="sm" onclick={() => void center.refresh()}>
						Try again
					</Button>
				</div>
			{:else if list.length === 0}
				<div class="flex flex-col items-center gap-2 px-6 py-12 text-center">
					<span class="flex size-10 items-center justify-center rounded-full bg-hover text-ink3">
						<BellOffIcon class="size-5" />
					</span>
					<p class="text-[13px] font-medium text-ink">
						{tab === 'unread' ? 'You’re all caught up' : 'No notifications yet'}
					</p>
					<p class="text-[12.5px] text-ink3">
						Assignments, mentions and comments on your tasks show up here.
					</p>
				</div>
			{:else}
				<ul class="flex flex-col gap-0.5">
					{#each list as notification (notification.id)}
						<li><NotificationItem {notification} onOpen={() => (open = false)} /></li>
					{/each}
				</ul>
			{/if}
		</div>
		<footer class="border-t border-line2 p-1.5">
			<Button
				variant="ghost"
				href={resolve('/(protected)/notifications')}
				class="h-8 w-full text-[12.5px] font-medium text-ink2"
				onclick={() => (open = false)}
			>
				View all notifications
			</Button>
		</footer>
	</Popover.Content>
</Popover.Root>
