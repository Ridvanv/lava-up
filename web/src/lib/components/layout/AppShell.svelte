<script lang="ts">
	import { ProfileAside, setProfileAside } from '#lib/features/people/profile-aside.svelte.js';
	import UserProfileAside from '#lib/features/people/UserProfileAside.svelte';
	import { PresenceCenter, setPresence } from '#lib/features/people/presence.svelte.js';
	import { onMount, setContext, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		NotificationCenter,
		setNotificationCenter
	} from '#lib/features/notifications/notification-center.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { ChatCenter, setChatCenter } from '#lib/features/chat/chat-center.svelte.js';
	import WorkNoteDialog from '#lib/features/tasks/WorkNoteDialog.svelte';
	import { navigating, page } from '$app/state';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import ShellNewDoc from '#lib/features/docs/ShellNewDoc.svelte';
	import CommandPalette from '#lib/features/search/CommandPalette.svelte';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import AppRail from './AppRail.svelte';
	import AppSidebar from './AppSidebar.svelte';
	import AppTopBar from './AppTopBar.svelte';
	import RouteSkeleton from './RouteSkeleton.svelte';
	import { routeShape } from './route-shape';
	import { SHELL_CONTEXT, ShellState } from './shell-state.svelte.js';

	let { spaces, children }: { spaces: readonly SpaceNode[]; children: Snippet } = $props();

	const shell = new ShellState();
	setContext(SHELL_CONTEXT, shell);
	$effect(() => {
		shell.spaces = spaces;
	});

	/** A task page fills the window (ClickUp's full-page task view): no rail, sidebar or top bar. */
	/** The chat opened in its own window (`/chat?window=chat`): just the conversation. */
	const popOut = $derived(
		page.route.id === '/(protected)/chat' && page.url.searchParams.get('window') === 'chat'
	);
	const focused = $derived(page.route.id === '/(protected)/tasks/[taskId]' || popOut);

	// Opening another page: its skeleton replaces the old page while the data loads. Only after a
	// short wait, so quick navigations do not flash; staying on the page (a filter in the URL) shows none.
	const opening = $derived(
		navigating.to !== null && navigating.to.url.pathname !== page.url.pathname
			? routeShape(navigating.to.route.id)
			: null
	);
	let skeleton = $state<ReturnType<typeof routeShape> | null>(null);
	$effect(() => {
		const shape = opening;

		if (shape === null) {
			skeleton = null;

			return;
		}
		const timer = setTimeout(() => (skeleton = shape), 150);

		return () => clearTimeout(timer);
	});

	const isTyping = (target: EventTarget | null) =>
		target instanceof HTMLElement &&
		(target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName));

	// ⌘K / Ctrl+K opens the command palette anywhere; `/` too and `[` toggles the sidebar, unless typing (13.7).
	function onKeydown(event: KeyboardEvent): void {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			shell.paletteOpen = !shell.paletteOpen;
		} else if (event.key === '[' && !focused && !isTyping(event.target) && !shell.paletteOpen) {
			shell.sidebarOpen = !shell.sidebarOpen;
		} else if (event.key === '/' && !isTyping(event.target) && !shell.paletteOpen) {
			event.preventDefault();
			shell.paletteOpen = true;
		}
	}

	// One profile aside for the whole app; any avatar opens it (UserProfileTrigger).
	const profileAside = setProfileAside(new ProfileAside());

	// Notifications for the bell and the inbox: the live stream runs while the user is signed in.
	const notifications = setNotificationCenter(
		new NotificationCenter(getAppProvider().client, (href) => goto(href))
	);
	const chat = setChatCenter(new ChatCenter(getAppProvider().client));
	// Online dots and statuses on avatars; also tells the server we are here.
	const presence = setPresence(new PresenceCenter(getAppProvider().api));
	onMount(() => {
		notifications.start();
		chat.start();
		const stopPresence = presence.start();

		return () => {
			notifications.stop();
			chat.stop();
			stopPresence();
		};
	});
</script>

<!-- A user mention anywhere (comments, descriptions, docs, notifications) opens their profile. -->
<svelte:window
	onkeydown={onKeydown}
	onclickcapture={(event: MouseEvent) => {
		// Capture: a mention inside a clickable row (a notification, a task card) opens the profile
		// instead of the row.
		const target = event.target instanceof Element ? event.target.closest('[data-mention]') : null;
		const userId = target?.getAttribute('data-user-id');

		if (target === null || !userId) return;
		event.preventDefault();
		event.stopPropagation();
		profileAside.show({
			user_id: userId,
			display_name: target.textContent.replace(/^@/, '')
		});
	}}
/>

<Tooltip.Provider delayDuration={200}>
	<div class="relative flex h-dvh flex-col overflow-hidden bg-app">
		{#if !focused}<AppTopBar onSearch={() => (shell.paletteOpen = true)} />{/if}
		<div class="flex min-h-0 flex-1">
			{#if !focused}
				<AppRail />
				{#if shell.sidebarOpen}<AppSidebar {spaces} />{/if}
			{/if}
			<!-- Content and the docked profile aside share the row: the aside narrows the page. -->
			<div class="relative flex min-w-0 flex-1">
				<main class="min-w-0 flex-1 overflow-y-auto bg-panel">
					{#if skeleton !== null}<RouteSkeleton shape={skeleton} />{:else}{@render children()}{/if}
				</main>
				<UserProfileAside aside={profileAside} />
			</div>
		</div>
	</div>
	<CommandPalette {spaces} />
	<ShellNewDoc />
	<WorkNoteDialog />
</Tooltip.Provider>
