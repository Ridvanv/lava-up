<script lang="ts">
	import BellOffIcon from '@lucide/svelte/icons/bell-off';
	import CheckCheckIcon from '@lucide/svelte/icons/check-check';
	import InboxIcon from '@lucide/svelte/icons/inbox';
	import type { NotificationResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import NotificationItem from '#lib/features/notifications/NotificationItem.svelte';
	import { getNotificationCenter } from '#lib/features/notifications/notification-center.svelte.js';
	import {
		dayGroup,
		inKindGroup,
		KIND_GROUPS,
		type DayGroup,
		type KindGroupId
	} from '#lib/features/notifications/notification-format.js';
	import { cn } from '#lib/utils.js';

	const center = getNotificationCenter();
	let show = $state<'all' | 'unread'>('all');
	let kind = $state<KindGroupId>('all');

	const visible = $derived(
		center.items.filter(
			(item) => (show === 'all' || item.read_at === null) && inKindGroup(item.kind, kind)
		)
	);
	/** Newest first, cut into Today / Yesterday / This week / Older. */
	const sections = $derived.by(() => {
		const now = new Date();
		const order: DayGroup[] = ['Today', 'Yesterday', 'This week', 'Older'];
		const byDay = visible.reduce<Partial<Record<DayGroup, NotificationResponse[]>>>((all, item) => {
			const day = dayGroup(item.created_at, now);

			all[day] = [...(all[day] ?? []), item];

			return all;
		}, {});

		return order.flatMap((day) => {
			const items = byDay[day];

			return items === undefined ? [] : [{ day, items }];
		});
	});
	const filtered = $derived(show !== 'all' || kind !== 'all');
	const showTabs = [
		{ id: 'all', label: 'All' },
		{ id: 'unread', label: 'Unread' }
	] as const;
</script>

<svelte:head>
	<title>{center.unread > 0 ? `(${center.unread}) ` : ''}Notifications · Lava Up</title>
</svelte:head>

<div class="mx-auto flex w-full max-w-[880px] flex-col gap-6 px-4 pt-6 pb-16 sm:px-8 sm:pt-10">
	<header class="flex flex-wrap items-end justify-between gap-4">
		<div class="flex items-center gap-3">
			<span class="flex size-10 items-center justify-center rounded-xl bg-lava/15 text-lava2">
				<InboxIcon class="size-5" />
			</span>
			<div class="flex flex-col gap-0.5">
				<h1 class="text-[22px] leading-tight font-semibold text-ink">Notifications</h1>
				<p class="text-[13px] text-ink3">
					{#if center.unread > 0}
						<span class="text-ink2 tnum">{center.unread}</span> unread · updates arrive live
					{:else}
						You’re all caught up · updates arrive live
					{/if}
				</p>
			</div>
		</div>
		<Button
			variant="outline"
			size="sm"
			class="gap-1.5"
			disabled={center.unread === 0}
			onclick={() => void center.markAllRead()}
		>
			<CheckCheckIcon class="size-4" /> Mark all read
		</Button>
	</header>

	<div class="flex flex-col gap-3 border-b border-line2 pb-3 sm:flex-row sm:items-center">
		<div class="flex w-fit gap-0.5 rounded-lg bg-card2 p-0.5" role="tablist" aria-label="Show">
			{#each showTabs as item (item.id)}
				<Button
					variant="ghost"
					size="sm"
					role="tab"
					aria-selected={show === item.id}
					class={cn(
						'h-7 rounded-md px-3 text-[12.5px] font-medium text-ink2 hover:bg-transparent hover:text-ink',
						show === item.id && 'bg-hover text-ink shadow-sm hover:bg-hover'
					)}
					onclick={() => (show = item.id)}
				>
					{item.label}
					{#if item.id === 'unread' && center.unread > 0}
						<span class="text-ink3 tnum">{center.unread}</span>
					{/if}
				</Button>
			{/each}
		</div>
		<div class="flex flex-wrap gap-1.5 sm:ml-auto" aria-label="Kind">
			{#each KIND_GROUPS as group (group.id)}
				<Button
					variant="ghost"
					size="sm"
					aria-pressed={kind === group.id}
					class={cn(
						'h-7 rounded-full border border-line px-3 text-[12px] font-normal text-ink2',
						kind === group.id && 'border-lava/50 bg-lava/15 text-ink hover:bg-lava/20'
					)}
					onclick={() => (kind = group.id)}
				>
					{group.label}
				</Button>
			{/each}
		</div>
	</div>

	{#if !center.loaded}
		<div class="flex flex-col gap-5" aria-label="Loading notifications">
			{#each Array.from({ length: 6 }, (_, index) => index) as index (index)}
				<div class="flex gap-3 px-4">
					<Skeleton class="size-7 rounded-full" />
					<div class="flex flex-1 flex-col gap-2">
						<Skeleton class="h-4 w-3/5" />
						<Skeleton class="h-3 w-16" />
					</div>
				</div>
			{/each}
		</div>
	{:else if center.failed}
		<div class="flex flex-col items-center gap-3 py-20 text-center">
			<p class="text-[14px] text-ink2">Notifications could not be loaded.</p>
			<Button variant="outline" size="sm" onclick={() => void center.refresh()}>Try again</Button>
		</div>
	{:else if sections.length === 0}
		<div class="flex flex-col items-center gap-3 py-20 text-center">
			<span class="flex size-12 items-center justify-center rounded-full bg-hover text-ink3">
				<BellOffIcon class="size-6" />
			</span>
			<p class="text-[15px] font-medium text-ink">
				{filtered ? 'Nothing matches these filters' : 'No notifications yet'}
			</p>
			<p class="max-w-sm text-[13px] text-ink3">
				{#if filtered}
					{center.next !== null
						? 'Older notifications may still match: load more below or clear the filters.'
						: 'Try another filter.'}
				{:else}
					When someone assigns you, mentions you or comments on a task you watch, it shows up here
					right away.
				{/if}
			</p>
			{#if filtered}
				<Button
					variant="ghost"
					size="sm"
					onclick={() => {
						show = 'all';
						kind = 'all';
					}}
				>
					Clear filters
				</Button>
			{/if}
		</div>
	{:else}
		<div class="flex flex-col gap-6">
			{#each sections as section (section.day)}
				<section class="flex flex-col gap-2" aria-labelledby="day-{section.day}">
					<h2
						id="day-{section.day}"
						class="px-1 text-[11.5px] font-semibold tracking-wide text-ink3 uppercase"
					>
						{section.day}
					</h2>
					<ul class="flex flex-col gap-0.5 rounded-xl border border-line2 bg-card p-1">
						{#each section.items as notification (notification.id)}
							<li><NotificationItem {notification} size="comfortable" /></li>
						{/each}
					</ul>
				</section>
			{/each}
		</div>
	{/if}

	{#if center.loaded && center.next !== null}
		<div class="flex justify-center">
			<Button
				variant="outline"
				size="sm"
				class="gap-2"
				disabled={center.loadingMore}
				onclick={() => void center.loadMore()}
			>
				{#if center.loadingMore}<Spinner class="size-3.5" />{/if}
				Load older notifications
			</Button>
		</div>
	{/if}
</div>
