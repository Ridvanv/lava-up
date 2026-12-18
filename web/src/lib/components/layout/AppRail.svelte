<script lang="ts">
	import CalendarDaysIcon from '@lucide/svelte/icons/calendar-days';
	import HouseIcon from '@lucide/svelte/icons/house';
	import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
	import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
	import UsersIcon from '@lucide/svelte/icons/users';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getChatCenter } from '#lib/features/chat/chat-center.svelte.js';
	import { badgeCount } from '#lib/features/notifications/notification-format.js';
	import { cn } from '#lib/utils.js';

	const chat = getChatCenter();
	const items = $derived([
		{ label: 'Home', href: resolve('/(protected)/dashboard'), icon: HouseIcon, badge: 0 },
		{ label: 'Planner', href: resolve('/(protected)/planner'), icon: CalendarDaysIcon, badge: 0 },
		{
			label: 'Chat',
			href: resolve('/(protected)/chat'),
			icon: MessagesSquareIcon,
			badge: chat.unread
		},
		{
			label: 'Dashboards',
			href: resolve('/(protected)/dashboards'),
			icon: LayoutDashboardIcon,
			badge: 0
		},
		{ label: 'Teams', href: resolve('/(protected)/people'), icon: UsersIcon, badge: 0 }
	]);
</script>

<nav aria-label="Sections" class="flex w-[68px] shrink-0 flex-col items-center gap-1 bg-rail py-2">
	{#each items as item (item.label)}
		<a
			href={item.href}
			aria-current={page.url.pathname === item.href || page.url.pathname.startsWith(`${item.href}/`)
				? 'page'
				: undefined}
			class="relative flex w-[62px] flex-col items-center gap-1 rounded-lg px-0.5 py-2 text-[10.5px] leading-tight font-medium tracking-tight whitespace-nowrap text-ink hover:bg-white/5 aria-[current=page]:bg-rail-active/60"
		>
			<item.icon class="size-4" />
			{item.label}
			{#if item.badge > 0}
				<span
					class={cn(
						'absolute top-1 right-2 min-w-4 rounded-full bg-lava px-1 text-center text-[10px] leading-4 font-semibold text-white tnum'
					)}
				>
					{badgeCount(item.badge)}
				</span>
			{/if}
		</a>
	{/each}
</nav>
