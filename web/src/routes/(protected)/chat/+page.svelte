<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import HashIcon from '@lucide/svelte/icons/hash';
	import LockIcon from '@lucide/svelte/icons/lock';
	import LogOutIcon from '@lucide/svelte/icons/log-out';
	import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
	import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
	import MoreHorizontalIcon from '@lucide/svelte/icons/ellipsis';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PictureInPicture2Icon from '@lucide/svelte/icons/picture-in-picture-2';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import UsersIcon from '@lucide/svelte/icons/users';
	import XIcon from '@lucide/svelte/icons/x';
	import type {
		ChannelMemberResponse,
		ChannelResponse,
		ChatMessageResponse,
		Mention
	} from '@lavaup/sdk/rest';
	import { onMount, tick, untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import Emoji from '#lib/features/chat/Emoji.svelte';
	import PresenceAvatar from '#lib/features/people/PresenceAvatar.svelte';
	import { getPresence } from '#lib/features/people/presence.svelte.js';
	import { getProfileAside } from '#lib/features/people/profile-aside.svelte.js';
	import { lastSeen, statusLine } from '#lib/features/people/profile-text.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { getChatCenter } from '#lib/features/chat/chat-center.svelte.js';
	import { continues, dayLabel } from '#lib/features/chat/chat-text.js';
	import Composer from '#lib/features/chat/Composer.svelte';
	import MessageBody from '#lib/features/chat/MessageBody.svelte';
	import NewChannelDialog from '#lib/features/chat/NewChannelDialog.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const center = getChatCenter();
	const user = getUserProvider();
	const meId = $derived(user.me?.id ?? null);
	const presence = getPresence();
	const profile = getProfileAside();
	/** This page opened in its own window (`?window=chat`): keep that in every link. */
	const popOut = $derived(page.url.searchParams.get('window') === 'chat');
	const PAGE = 50;

	// The shell's center keeps the list live; the page's load seeds it on first paint.
	const channels = $derived(center.loaded ? center.channels : data.channels);
	let filter = $state('');
	let newChannel = $state(page.url.searchParams.get('new') === '1');
	let dmOpen = $state(false);
	let messages = $state<ChatMessageResponse[]>([]);
	let loading = $state(false);
	let hasOlder = $state(false);
	let threadOf = $state<ChatMessageResponse | null>(null);
	let replies = $state<ChatMessageResponse[]>([]);
	let editing = $state<string | null>(null);
	let members = $state<ChannelMemberResponse[]>([]);
	let scroller = $state<HTMLDivElement | null>(null);
	let now = $state(Date.now());

	const selectedId = $derived(page.url.searchParams.get('c') ?? channels[0]?.id ?? null);
	const current = $derived(channels.find((channel) => channel.id === selectedId) ?? null);
	// Only the id: the channel object is replaced whenever unread counts change.
	const currentId = $derived(current?.id ?? null);
	const needle = $derived(filter.trim().toLowerCase());
	const named = $derived(
		channels.filter(
			(channel) => channel.kind === 'channel' && channel.name.toLowerCase().includes(needle)
		)
	);
	const direct = $derived(
		channels.filter(
			(channel) => channel.kind === 'direct' && channel.name.toLowerCase().includes(needle)
		)
	);
	const names = $derived(
		new Map(data.people.map((person) => [person.user_id, person.display_name]))
	);
	const typingNames = $derived(
		current === null
			? []
			: center
					.typingIn(current.id, now)
					.filter((id) => id !== meId)
					.map((id) => names.get(id) ?? 'Someone')
	);

	onMount(() => {
		const off = center.onMessage((channelId) => {
			if (channelId === currentId) void refreshLatest(channelId);
		});
		const clock = setInterval(() => (now = Date.now()), 1000);

		return () => {
			off();
			clearInterval(clock);
		};
	});

	$effect(() => {
		const id = currentId;

		if (id === null) return;
		untrack(() => {
			threadOf = null;
			editing = null;
			void open(id);
		});
	});

	function select(id: string): void {
		void goto(`${resolve('/(protected)/chat')}?c=${id}${popOut ? '&window=chat' : ''}`);
	}

	/** Opens the chat in its own window so you can keep working in this one. */
	function openWindow(): void {
		const url = `${resolve('/(protected)/chat')}?window=chat${currentId === null ? '' : `&c=${currentId}`}`;

		window.open(url, 'lavaup-chat', 'popup,width=980,height=760');
	}

	function showProfile(userId: string | null, name: string | null): void {
		if (userId !== null) profile?.show({ user_id: userId, display_name: name ?? 'Former member' });
	}

	async function open(id: string): Promise<void> {
		loading = true;
		messages = [];
		try {
			const [page, people] = await Promise.all([
				api.chat.messages(id, { limit: PAGE }),
				api.chat.members(id)
			]);

			if (currentId !== id) return;
			messages = [...page].reverse();
			members = people;
			hasOlder = page.length === PAGE;
			await markRead(id);
			await scrollToEnd();
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not open the conversation.'));
		} finally {
			loading = false;
		}
	}

	async function markRead(id: string): Promise<void> {
		center.markRead(id);
		await api.chat.markRead(id).catch(() => undefined);
	}

	function nearEnd(): boolean {
		if (scroller === null) return true;

		return scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 160;
	}

	async function scrollToEnd(): Promise<void> {
		await tick();
		scroller?.scrollTo({ top: scroller.scrollHeight });
	}

	function merge(
		into: ChatMessageResponse[],
		fresh: readonly ChatMessageResponse[]
	): ChatMessageResponse[] {
		const ids = new Set(fresh.map((message) => message.id));

		return [...into.filter((message) => !ids.has(message.id)), ...fresh].sort((left, right) =>
			left.id < right.id ? -1 : 1
		);
	}

	async function refreshLatest(id: string): Promise<void> {
		const stick = nearEnd();
		const fresh = await api.chat.messages(id, { limit: PAGE }).catch(() => null);

		if (fresh === null || currentId !== id) return;
		messages = merge(messages, fresh);
		if (threadOf !== null) await loadThread(threadOf);
		await markRead(id);
		if (stick) await scrollToEnd();
	}

	async function loadOlder(): Promise<void> {
		const first = messages[0];

		if (current === null || first === undefined) return;
		const height = scroller?.scrollHeight ?? 0;
		const older = await api.chat.messages(current.id, { limit: PAGE, before: first.id });

		hasOlder = older.length === PAGE;
		messages = merge(messages, older);
		await tick();
		if (scroller !== null) scroller.scrollTop = scroller.scrollHeight - height;
	}

	async function loadThread(parent: ChatMessageResponse): Promise<void> {
		const page = await api.chat.messages(parent.channel_id, { parent_id: parent.id, limit: 100 });

		replies = [...page].reverse();
		threadOf = messages.find((message) => message.id === parent.id) ?? parent;
	}

	async function send(
		body: string,
		mentions: Mention[],
		parentId: string | null = null
	): Promise<void> {
		if (current === null) return;
		try {
			const message = await api.chat.post(current.id, { body, mentions, parent_id: parentId });

			if (parentId === null) {
				messages = merge(messages, [message]);
				await scrollToEnd();
			} else if (threadOf !== null) {
				replies = merge(replies, [message]);
			}
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not send the message.'));
			throw error;
		}
	}

	async function edit(
		message: ChatMessageResponse,
		body: string,
		mentions: Mention[]
	): Promise<void> {
		try {
			const saved = await api.chat.edit(message.id, { body, mentions });

			messages = merge(messages, [saved]);
			if (message.parent_id !== null) replies = merge(replies, [saved]);
			editing = null;
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not save the message.'));
			throw error;
		}
	}

	async function remove(message: ChatMessageResponse): Promise<void> {
		try {
			await api.chat.delete(message.id);
			if (current !== null) await refreshLatest(current.id);
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not delete the message.'));
		}
	}

	async function join(): Promise<void> {
		if (current === null || meId === null) return;
		await api.chat.addMember(current.id, { user_id: meId });
		await center.refresh();
		members = await api.chat.members(current.id);
	}

	async function leave(): Promise<void> {
		if (current === null || meId === null) return;
		await api.chat.removeMember(current.id, meId);
		await center.refresh();
	}

	async function archive(): Promise<void> {
		if (current === null) return;
		try {
			await api.chat.archive(current.id);
			await center.refresh();
			void goto(resolve('/(protected)/chat'));
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not archive the channel.'));
		}
	}

	async function startDirect(userId: string): Promise<void> {
		dmOpen = false;
		try {
			const channel = await api.chat.direct({ user_id: userId });

			await center.refresh();
			select(channel.id);
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not open the conversation.'));
		}
	}

	async function created(channel: ChannelResponse): Promise<void> {
		await center.refresh();
		select(channel.id);
	}

	const time = (iso: string) =>
		new Date(iso).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
	const typing = () => {
		if (current !== null) void api.chat.typing(current.id).catch(() => undefined);
	};
	const canArchive = $derived(
		current !== null &&
			current.kind === 'channel' &&
			(current.created_by === meId || user.can('workspaces.manage'))
	);
	const row =
		'flex h-8 w-full items-center justify-start gap-2 rounded-lg px-2 text-left text-[13.5px] font-normal text-ink2 hover:bg-hover/70 hover:text-ink';
	const sectionLabel = 'px-2 pt-4 pb-1 text-[11.5px] font-medium text-ink3';
	const directPerson = $derived(
		current?.kind === 'direct' && current.direct_user_id !== null
			? (presence?.get(current.direct_user_id) ?? null)
			: null
	);
</script>

<svelte:head>
	<title
		>{current === null ? 'Chat' : `${current.kind === 'channel' ? '#' : ''}${current.name}`} · Lava Up</title
	>
</svelte:head>

<div class="flex h-full min-h-0 bg-panel">
	<aside
		class={cn('flex shrink-0 flex-col bg-side/50', popOut ? 'w-60' : 'w-72')}
		aria-label="Conversations"
	>
		<div class="flex items-center gap-2 px-4 pt-4 pb-3">
			<h1 class="flex-1 text-[16px] font-semibold text-ink">Chat</h1>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button
							{...props}
							variant="ghost"
							size="icon-sm"
							class="text-ink2"
							aria-label="New conversation"
						>
							<PlusIcon />
						</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-52">
					<DropdownMenu.Item onSelect={() => (newChannel = true)}>
						<HashIcon /> New channel
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => (dmOpen = true)}>
						<MessageSquareTextIcon /> New direct message
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
		<div class="px-3 pb-1">
			<InputGroup.Root class="h-8 border-transparent bg-hover/50">
				<InputGroup.Addon><SearchIcon /></InputGroup.Addon>
				<InputGroup.Input placeholder="Find a conversation" bind:value={filter} />
			</InputGroup.Root>
		</div>
		<div class="min-h-0 flex-1 overflow-y-auto px-2 pb-4">
			<p class={sectionLabel}>Channels</p>
			{#each named as channel (channel.id)}
				{@const unread = channel.unread_count > 0}
				<Button
					variant="ghost"
					class={cn(
						row,
						channel.id === current?.id && 'bg-hover text-ink',
						unread && 'font-semibold text-ink'
					)}
					onclick={() => select(channel.id)}
				>
					{#if channel.is_private}<LockIcon class="size-3.5 text-ink3" />{:else}<HashIcon
							class="size-3.5 text-ink3"
						/>{/if}
					<span class={cn('truncate', !channel.joined && 'text-ink3')}>{channel.name}</span>
					{#if unread}
						<span
							class="ml-auto min-w-5 rounded-full bg-lava px-1.5 text-center text-[11px] leading-[18px] font-semibold text-white tnum"
						>
							{channel.unread_count}
						</span>
					{/if}
				</Button>
			{:else}
				<p class="px-2 py-1 text-[12.5px] text-ink3">No channels yet.</p>
			{/each}
			<div class="flex items-center justify-between pr-1">
				<p class={sectionLabel}>Direct messages</p>
				<Button
					variant="ghost"
					size="icon-xs"
					class="mt-3 text-ink3"
					aria-label="New direct message"
					onclick={() => (dmOpen = true)}
				>
					<PlusIcon />
				</Button>
			</div>
			{#each direct as channel (channel.id)}
				{@const unread = channel.unread_count > 0}
				{@const them =
					channel.direct_user_id === null ? null : (presence?.get(channel.direct_user_id) ?? null)}
				<Button
					variant="ghost"
					class={cn(
						row,
						channel.id === current?.id && 'bg-hover text-ink',
						unread && 'font-semibold text-ink'
					)}
					onclick={() => select(channel.id)}
				>
					<span class="relative inline-flex">
						<UserAvatar
							userId={channel.direct_user_id ?? channel.id}
							name={channel.name}
							class="ring-0"
						/>
						{#if them?.online}
							<span
								class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full bg-ok ring-[1.5px] ring-side"
								aria-label="Online"
							></span>
						{/if}
					</span>
					<span class="truncate">{channel.name}</span>
					{#if them?.status?.emoji}
						<Emoji glyph={them.status.emoji} class="size-4 shrink-0" />
					{/if}
					{#if unread}
						<span
							class="ml-auto min-w-5 rounded-full bg-lava px-1.5 text-center text-[11px] leading-[18px] font-semibold text-white tnum"
						>
							{channel.unread_count}
						</span>
					{/if}
				</Button>
			{:else}
				<p class="px-2 py-1 text-[12.5px] text-ink3">Start one with the + button.</p>
			{/each}
		</div>
	</aside>

	<section class="flex min-w-0 flex-1 flex-col" aria-label="Conversation">
		{#if current === null}
			<div class="m-auto grid max-w-sm justify-items-center gap-3 text-center">
				<span class="flex size-12 items-center justify-center rounded-2xl bg-lava/15 text-lava2">
					<MessagesSquareIcon class="size-6" />
				</span>
				<h2 class="text-[16px] font-semibold text-ink">Talk with your team</h2>
				<p class="text-[13px] text-ink2">
					Create a channel for a topic or message someone directly. Mention tasks, sprints, docs and
					GitHub branches with @.
				</p>
				<Button onclick={() => (newChannel = true)}><PlusIcon /> New channel</Button>
			</div>
		{:else}
			<header class="flex h-14 shrink-0 items-center gap-3 px-5">
				{#if current.kind === 'direct' && current.direct_user_id !== null}
					<PresenceAvatar
						userId={current.direct_user_id}
						name={current.name}
						size="default"
						class="size-8"
					/>
				{:else}
					<span class="flex size-8 items-center justify-center rounded-lg bg-hover text-ink2">
						{#if current.is_private}<LockIcon class="size-4" />{:else}<HashIcon
								class="size-4"
							/>{/if}
					</span>
				{/if}
				<div class="grid min-w-0 flex-1">
					{#if current.kind === 'direct' && current.direct_user_id !== null}
						<Button
							variant="ghost"
							class="h-auto w-fit justify-start px-0 text-[15px] font-semibold text-ink hover:bg-transparent hover:underline"
							onclick={() => showProfile(current.direct_user_id, current.name)}
						>
							{current.name}
						</Button>
					{:else}
						<h2 class="truncate text-[15px] font-semibold text-ink">{current.name}</h2>
					{/if}
					<p class="flex items-center gap-1.5 truncate text-[12px] text-ink3">
						{#if current.kind === 'direct'}
							{#if directPerson?.status}
								{#if directPerson.status.emoji}<Emoji
										glyph={directPerson.status.emoji}
										class="size-3.5"
									/>{/if}
								<span class="truncate">
									{statusLine(directPerson)}
								</span>
								<span aria-hidden="true">·</span>
							{/if}
							{directPerson?.online ? 'Online' : lastSeen(directPerson?.last_seen_at ?? null)}
						{:else}
							{current.topic ??
								(current.workspace_name === null
									? 'Everyone in the workspace'
									: `Members of ${current.workspace_name}`)}
						{/if}
					</p>
				</div>
				{#if current.kind === 'channel'}
					<Popover.Root>
						<Popover.Trigger>
							{#snippet child({ props })}
								<Button {...props} variant="ghost" size="sm" class="gap-1.5 text-ink2">
									<UsersIcon />
									{members.length}
								</Button>
							{/snippet}
						</Popover.Trigger>
						<Popover.Content align="end" class="w-64 p-2">
							<p class="px-2 pt-1 pb-2 text-[12px] font-semibold text-ink">Members</p>
							<ul class="grid max-h-64 gap-0.5 overflow-y-auto">
								{#each members as member (member.user_id)}
									{@const them = presence?.get(member.user_id) ?? null}
									<li>
										<Button
											variant="ghost"
											class="h-8 w-full justify-start gap-2 px-2 text-[13px] font-normal text-ink"
											onclick={() => showProfile(member.user_id, member.display_name)}
										>
											<span class="relative inline-flex">
												<UserAvatar
													userId={member.user_id}
													name={member.display_name}
													size="sm"
													class="ring-0"
												/>
												{#if them?.online}
													<span
														class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full bg-ok ring-[1.5px] ring-popover"
													></span>
												{/if}
											</span>
											<span class="truncate">{member.display_name}</span>
											{#if them?.status?.emoji}
												<Emoji glyph={them.status.emoji} class="ml-auto size-4" />
											{/if}
										</Button>
									</li>
								{/each}
							</ul>
						</Popover.Content>
					</Popover.Root>
					{#if !current.joined}
						<Button size="sm" onclick={() => void join()}>Join</Button>
					{/if}
				{/if}
				{#if !popOut}
					<Tooltip.Root>
						<Tooltip.Trigger>
							{#snippet child({ props })}
								<Button
									{...props}
									variant="ghost"
									size="icon-sm"
									class="text-ink2"
									aria-label="Open chat in a new window"
									onclick={openWindow}
								>
									<PictureInPicture2Icon />
								</Button>
							{/snippet}
						</Tooltip.Trigger>
						<Tooltip.Content>Open in a new window</Tooltip.Content>
					</Tooltip.Root>
				{/if}
				{#if current.kind === 'channel'}
					<DropdownMenu.Root>
						<DropdownMenu.Trigger>
							{#snippet child({ props })}
								<Button
									{...props}
									variant="ghost"
									size="icon-sm"
									class="text-ink2"
									aria-label="Channel actions"
								>
									<MoreHorizontalIcon />
								</Button>
							{/snippet}
						</DropdownMenu.Trigger>
						<DropdownMenu.Content align="end" class="w-48">
							<DropdownMenu.Item disabled={!current.joined} onSelect={() => void leave()}>
								<LogOutIcon /> Leave channel
							</DropdownMenu.Item>
							<DropdownMenu.Item disabled={!canArchive} onSelect={() => void archive()}>
								<ArchiveIcon /> Archive channel
							</DropdownMenu.Item>
						</DropdownMenu.Content>
					</DropdownMenu.Root>
				{/if}
			</header>

			<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-5 pb-2">
				<div class="mx-auto max-w-[920px]">
					{#if loading}
						<div class="grid gap-5 pt-4">
							{#each [0, 1, 2, 3] as index (index)}
								<div class="flex gap-3">
									<Skeleton class="size-9 rounded-full" />
									<div class="grid flex-1 gap-2">
										<Skeleton class="h-3 w-32" /><Skeleton class="h-3 w-2/3" />
									</div>
								</div>
							{/each}
						</div>
					{:else}
						{#if hasOlder}
							<div class="flex justify-center py-3">
								<Button
									variant="ghost"
									size="sm"
									class="text-ink2"
									onclick={() => void loadOlder()}
								>
									Load older messages
								</Button>
							</div>
						{:else}
							<div class="grid gap-1 pt-8 pb-4">
								{#if current.kind === 'direct' && current.direct_user_id !== null}
									<PresenceAvatar
										userId={current.direct_user_id}
										name={current.name}
										size="default"
										class="mb-2 size-14 text-[18px]"
									/>
								{:else}
									<span
										class="mb-2 flex size-14 items-center justify-center rounded-2xl bg-lava/15 text-lava2"
									>
										{#if current.is_private}<LockIcon class="size-6" />{:else}<HashIcon
												class="size-6"
											/>{/if}
									</span>
								{/if}
								<h3 class="text-[20px] font-semibold text-ink">
									{current.kind === 'channel' ? `Welcome to #${current.name}` : current.name}
								</h3>
								<p class="text-[13.5px] text-ink3">
									{current.kind === 'channel'
										? 'This is the very beginning of the channel.'
										: `This is the start of your conversation with ${current.name}.`}
								</p>
							</div>
						{/if}
						{#each messages as message, index (message.id)}
							{@const previous = messages[index - 1]}
							{@const newDay =
								previous === undefined ||
								previous.created_at.slice(0, 10) !== message.created_at.slice(0, 10)}
							{@const grouped = !newDay && continues(previous, message)}
							{#if newDay}
								<div class="sticky top-0 z-10 flex justify-center py-2">
									<span
										class="rounded-full bg-panel/90 px-3 py-0.5 text-[11.5px] font-medium text-ink3 shadow-[0_0_0_1px_var(--color-line2)] backdrop-blur"
									>
										{dayLabel(message.created_at, new Date(now))}
									</span>
								</div>
							{/if}
							{@render messageRow(message, grouped, false)}
						{/each}
					{/if}
				</div>
			</div>

			<div class="px-5 pb-4">
				<div class="mx-auto max-w-[920px]">
					<p class="h-5 px-1 text-[11.5px] text-ink3" aria-live="polite">
						{#if typingNames.length === 1}{typingNames[0]} is typing…{:else if typingNames.length > 1}{typingNames.length}
							people are typing…{/if}
					</p>
					{#if current.kind === 'channel' && !current.joined && current.is_private}
						<p class="text-[13px] text-ink3">You are not in this channel.</p>
					{:else}
						{#key current.id}
							<Composer
								placeholder={current.kind === 'channel'
									? `Message #${current.name}`
									: `Message ${current.name}`}
								onSend={(body: string, mentions: Mention[]) => send(body, mentions)}
								onTyping={typing}
								autofocus
							/>
						{/key}
					{/if}
				</div>
			</div>
		{/if}
	</section>

	{#if threadOf !== null && current !== null}
		<aside class="flex w-[400px] shrink-0 flex-col bg-side/40" aria-label="Thread">
			<header class="flex h-14 shrink-0 items-center justify-between px-4">
				<div>
					<h2 class="text-[14px] font-semibold text-ink">Thread</h2>
					<p class="text-[12px] text-ink3">
						{current.kind === 'channel' ? `#${current.name}` : current.name}
					</p>
				</div>
				<Button
					variant="ghost"
					size="icon-sm"
					class="text-ink2"
					aria-label="Close thread"
					onclick={() => (threadOf = null)}
				>
					<XIcon />
				</Button>
			</header>
			<div class="min-h-0 flex-1 overflow-y-auto px-4 pb-4">
				{@render messageRow(threadOf, false, true)}
				<p class="my-3 text-[11.5px] font-medium text-ink3">
					{replies.length}
					{replies.length === 1 ? 'reply' : 'replies'}
				</p>
				{#each replies as reply, index (reply.id)}
					{@render messageRow(reply, continues(replies[index - 1], reply), true)}
				{/each}
			</div>
			<div class="px-4 pb-4">
				{#key threadOf.id}
					<Composer
						compact
						placeholder="Reply…"
						onSend={(body: string, mentions: Mention[]) =>
							send(body, mentions, threadOf?.id ?? null)}
						onTyping={typing}
						autofocus
					/>
				{/key}
			</div>
		</aside>
	{/if}
</div>

{#snippet messageRow(message: ChatMessageResponse, grouped: boolean, inThread: boolean)}
	{@const author = message.author_id === null ? null : (presence?.get(message.author_id) ?? null)}
	<article
		class={cn(
			'group/message relative -mx-3 flex gap-3 rounded-lg px-3 transition-colors hover:bg-hover/40',
			grouped ? 'py-0.5' : 'mt-3 pt-1.5 pb-0.5'
		)}
	>
		<div class="w-9 shrink-0">
			{#if !grouped}
				{#if message.author_id !== null}
					<PresenceAvatar
						userId={message.author_id}
						name={message.author_name ?? 'Former member'}
						size="default"
						class="size-9 text-[12px]"
					/>
				{:else if message.is_system}
					<span
						class="grid size-9 place-items-center rounded-full bg-gradient-to-br from-lava to-lava2 text-white"
						aria-hidden="true"
					>
						<SparklesIcon class="size-4" />
					</span>
				{:else}
					<UserAvatar userId={message.id} name="Former member" size="default" class="size-9" />
				{/if}
			{:else}
				<span
					class="hidden pt-0.5 text-right text-[10.5px] text-ink3 tnum group-hover/message:block"
				>
					{time(message.created_at)}
				</span>
			{/if}
		</div>
		<div class="min-w-0 flex-1">
			{#if !grouped}
				<p class="flex items-center gap-1.5 leading-5">
					<Button
						variant="ghost"
						class="h-auto px-0 text-[14px] font-semibold text-ink hover:bg-transparent hover:underline"
						disabled={message.author_id === null}
						onclick={() => showProfile(message.author_id, message.author_name)}
					>
						{message.is_system ? 'Lava Up' : (message.author_name ?? 'Former member')}
					</Button>
					{#if message.is_system}
						<span
							class="rounded bg-lava/10 px-1.5 py-px text-[10px] font-semibold tracking-wide text-lava uppercase"
						>
							App
						</span>
					{/if}
					{#if author?.status?.emoji}
						<Tooltip.Root>
							<Tooltip.Trigger>
								{#snippet child({ props })}
									<span {...props} class="inline-flex">
										<Emoji glyph={author.status?.emoji ?? ''} class="size-4" />
									</span>
								{/snippet}
							</Tooltip.Trigger>
							<Tooltip.Content>{statusLine(author)}</Tooltip.Content>
						</Tooltip.Root>
					{/if}
					<span class="text-[11.5px] text-ink3 tnum">{time(message.created_at)}</span>
					{#if message.edited_at !== null}<span class="text-[11px] text-ink3">(edited)</span>{/if}
				</p>
			{/if}
			{#if message.deleted}
				<p class="text-[14px] text-ink3 italic">This message was deleted.</p>
			{:else if editing === message.id}
				<div class="mt-1">
					<Composer
						compact
						placeholder="Edit message"
						initial={message.body}
						initialMentions={message.mentions}
						onSend={(body: string, mentions: Mention[]) => edit(message, body, mentions)}
						onCancel={() => (editing = null)}
						autofocus
					/>
				</div>
			{:else}
				<MessageBody body={message.body} mentions={message.mentions} />
				{#if grouped && message.edited_at !== null}<span class="text-[11px] text-ink3">
						(edited)
					</span>{/if}
			{/if}
			{#if !inThread && message.reply_count > 0}
				<Button
					variant="ghost"
					size="sm"
					class="mt-1 -ml-2 h-7 gap-1.5 text-[12.5px] font-medium text-lava2"
					onclick={() => void loadThread(message)}
				>
					<MessageSquareTextIcon class="size-3.5" />
					{message.reply_count}
					{message.reply_count === 1 ? 'reply' : 'replies'}
					{#if message.last_reply_at}<span class="font-normal text-ink3">
							· last {time(message.last_reply_at)}
						</span>{/if}
				</Button>
			{/if}
		</div>
		{#if !message.deleted && editing !== message.id}
			<div
				class="absolute -top-3 right-3 hidden items-center gap-0.5 rounded-lg bg-popover p-0.5 shadow-[0_4px_16px_rgba(0,0,0,.35),0_0_0_1px_var(--color-line)] group-hover/message:flex focus-within:flex"
			>
				{#if !inThread}
					<Button
						variant="ghost"
						size="icon-xs"
						aria-label="Reply in thread"
						onclick={() => void loadThread(message)}
					>
						<MessageSquareTextIcon />
					</Button>
				{/if}
				{#if message.author_id === meId}
					<Button
						variant="ghost"
						size="icon-xs"
						aria-label="Edit message"
						onclick={() => (editing = message.id)}
					>
						<PencilIcon />
					</Button>
				{/if}
				{#if message.author_id === meId || user.can('workspaces.manage')}
					<Button
						variant="ghost"
						size="icon-xs"
						aria-label="Delete message"
						onclick={() => void remove(message)}
					>
						<Trash2Icon />
					</Button>
				{/if}
			</div>
		{/if}
	</article>
{/snippet}

<NewChannelDialog
	bind:open={newChannel}
	spaces={data.spaces}
	people={data.people}
	{meId}
	onCreated={(channel: ChannelResponse) => void created(channel)}
/>

<Command.Dialog
	bind:open={dmOpen}
	title="New direct message"
	description="Pick a person to message"
>
	<Command.Input placeholder="Search people…" />
	<Command.List>
		<Command.Empty>Nobody matches.</Command.Empty>
		<Command.Group heading="People">
			{#each data.people.filter((person) => person.user_id !== meId) as person (person.user_id)}
				<Command.Item value={person.display_name} onSelect={() => void startDirect(person.user_id)}>
					<UserAvatar userId={person.user_id} name={person.display_name} size="sm" />
					{person.display_name}
				</Command.Item>
			{/each}
		</Command.Group>
	</Command.List>
</Command.Dialog>
