<script lang="ts">
	import CalendarPlusIcon from '@lucide/svelte/icons/calendar-plus';
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import ClockIcon from '@lucide/svelte/icons/clock';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import FilterIcon from '@lucide/svelte/icons/filter';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import MailIcon from '@lucide/svelte/icons/mail';
	import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
	import ShieldIcon from '@lucide/svelte/icons/shield';
	import SmilePlusIcon from '@lucide/svelte/icons/smile-plus';
	import SquareIcon from '@lucide/svelte/icons/square';
	import UsersIcon from '@lucide/svelte/icons/users';
	import XIcon from '@lucide/svelte/icons/x';
	import type {
		ProfileActivityResponse,
		ProfileCommentResponse,
		ProfileResponse,
		ProfileTaskResponse,
		TeamResponse,
		TimeOffKind
	} from '@lavaup/sdk/rest';
	import { SvelteSet } from 'svelte/reactivity';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import Emoji from '#lib/features/chat/Emoji.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { markdownHtml } from '#lib/features/tasks/markdown-html.js';
	import TeamBadge from '#lib/features/teams/TeamBadge.svelte';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getPresence } from './presence.svelte';
	import type { ProfileAside } from './profile-aside.svelte';
	import { asCategory, profileActivityLine } from './profile-activity';
	import { ROLE_LABELS, loadTeamsOf } from './profile-data';
	import { ago, dayGroup, lastSeen, localTime, statusLine } from './profile-text';
	import SetStatusDialog from './SetStatusDialog.svelte';

	// The person profile aside (ClickUp's profile panel): docked beside the page content. Who they
	// are, their status and presence, then tabs: what they did lately, their open tasks, their
	// comments and their teams. Everything is limited to work the viewer can see.
	type Props = { aside: ProfileAside };
	let { aside }: Props = $props();

	type Tab = 'activity' | 'tasks' | 'comments' | 'teams';

	const app = getAppProvider();
	const user = getUserProvider();
	const presence = getPresence();

	let profile = $state<ProfileResponse | null>(null);
	let activity = $state<ProfileActivityResponse[]>([]);
	let tasks = $state<ProfileTaskResponse[] | null>(null);
	let comments = $state<ProfileCommentResponse[] | null>(null);
	let teams = $state<TeamResponse[]>([]);
	let loading = $state(false);
	let tab = $state<Tab>('activity');
	const expanded = new SvelteSet<string>();
	let statusOpen = $state(false);
	let editingAbout = $state(false);
	let about = $state('');
	let now = $state(new Date());

	const person = $derived(aside.person);
	const source = $derived(aside.source);
	const isMe = $derived(person !== null && person.user_id === user.me?.id);
	const live = $derived(person === null ? null : (presence?.get(person.user_id) ?? null));
	const online = $derived(live?.online ?? profile?.online ?? false);
	const status = $derived(live?.status ?? profile?.status ?? null);
	const filtering = $derived(
		person !== null && source?.filter !== undefined && source.filter.active(person.user_id)
	);

	$effect(() => {
		const current = person;

		if (current === null || !aside.open) return;
		untrackLoad(current.user_id);
	});

	$effect(() => {
		const clock = setInterval(() => (now = new Date()), 30_000);

		return () => clearInterval(clock);
	});

	function untrackLoad(userId: string): void {
		loading = true;
		profile = null;
		activity = [];
		tasks = null;
		comments = null;
		teams = [];
		expanded.clear();
		editingAbout = false;
		tab = 'activity';
		void Promise.all([
			app.api.people.profile(userId).catch(() => null),
			app.api.people.activity(userId, { limit: 60 }).catch(() => []),
			loadTeamsOf(app.api, userId)
		]).then(([found, events, memberOf]) => {
			if (aside.person?.user_id !== userId) return;
			profile = found;
			activity = events;
			teams = memberOf;
			loading = false;
		});
	}

	async function openTab(next: Tab): Promise<void> {
		tab = next;
		const userId = person?.user_id;

		if (userId === undefined) return;
		if (next === 'tasks' && tasks === null) {
			const found = await app.api.people.tasks(userId).catch(() => []);

			if (aside.person?.user_id === userId) tasks = found;
		}
		if (next === 'comments' && comments === null) {
			const found = await app.api.people.comments(userId).catch(() => []);

			if (aside.person?.user_id === userId) comments = found;
		}
	}

	/** Consecutive changes to one task on one day become one card ("13 more updates"). */
	const days = $derived.by(() => {
		const out: { day: string; cards: { key: string; events: ProfileActivityResponse[] }[] }[] = [];

		for (const event of activity) {
			const day = dayGroup(event.occurred_at, now);
			let group = out.at(-1);

			if (group === undefined || group.day !== day) {
				group = { day, cards: [] };
				out.push(group);
			}
			const card = group.cards.at(-1);

			if (card !== undefined && card.events[0]?.task.id === event.task.id) card.events.push(event);
			else group.cards.push({ key: event.id, events: [event] });
		}

		return out;
	});

	function line(event: ProfileActivityResponse) {
		return person === null ? [] : profileActivityLine(event, person);
	}

	const who = $derived(isMe ? 'You' : (person?.display_name.split(' ')[0] ?? ''));

	async function saveAbout(): Promise<void> {
		try {
			profile = await app.api.people.updateProfile({
				description: about.trim() === '' ? null : about.trim()
			});
			editingAbout = false;
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not save your description.'));
		}
	}

	async function message(): Promise<void> {
		if (person === null) return;
		try {
			const channel = await app.api.chat.direct({ user_id: person.user_id });

			aside.open = false;
			await goto(`${resolve('/(protected)/chat')}?c=${channel.id}`);
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not open the conversation.'));
		}
	}

	// Time off for yourself, from the profile (the planner shows it).
	let timeOffOpen = $state(false);
	let offFrom = $state('');
	let offTo = $state('');
	let offKind = $state<TimeOffKind>('vacation');

	async function addTimeOff(): Promise<void> {
		if (offFrom === '') return;
		try {
			await app.api.planner.createTimeOff({
				start_date: offFrom,
				end_date: offTo === '' ? offFrom : offTo,
				kind: offKind,
				note: null,
				user_id: null
			});
			timeOffOpen = false;
			toast.success('Time off added to the planner.');
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not add the time off.'));
		}
	}

	const tabClass = (active: boolean) =>
		cn(
			'relative h-9 rounded-none px-0 text-[13px] font-medium text-ink3 hover:bg-transparent hover:text-ink',
			active &&
				'text-ink after:absolute after:inset-x-0 after:-bottom-px after:h-0.5 after:rounded-full after:bg-lava'
		);
	const infoRow = 'flex items-center gap-3 text-[13px] text-ink2';
</script>

<svelte:window
	onkeydown={(event: KeyboardEvent) => {
		if (event.key === 'Escape' && aside.open && !event.defaultPrevented) aside.open = false;
	}}
/>

{#if aside.open && person !== null}
	<aside
		aria-label={`${person.display_name}'s profile`}
		class="absolute inset-0 z-20 flex min-h-0 flex-col border-l border-line bg-panel md:static md:z-auto md:w-[400px] md:shrink-0 xl:w-[440px]"
	>
		<header class="relative flex gap-4 px-5 pt-5 pb-4">
			<div class="relative shrink-0">
				<UserAvatar
					userId={person.user_id}
					name={person.display_name}
					class="size-20 rounded-2xl text-[26px] ring-0"
					title=""
				/>
				{#if online}
					<span
						class="absolute -right-1 -bottom-1 size-4 rounded-full bg-ok ring-[3px] ring-panel"
						aria-hidden="true"
					></span>
				{/if}
			</div>
			<div class="grid min-w-0 flex-1 content-start gap-1 pt-1 pr-8">
				<DropdownMenu.Root>
					<DropdownMenu.Trigger>
						{#snippet child({ props })}
							<Button
								{...props}
								variant="ghost"
								class="h-auto w-fit max-w-full justify-start gap-1 px-0 text-[19px] font-semibold text-ink hover:bg-transparent"
							>
								<span class="truncate">{person.display_name}</span>
								<ChevronDownIcon class="size-4 text-ink3" />
							</Button>
						{/snippet}
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="start" class="w-52">
						{#if !isMe}
							<DropdownMenu.Item onSelect={() => void message()}>
								<MessageSquareTextIcon /> Send a message
							</DropdownMenu.Item>
						{:else}
							<DropdownMenu.Item onSelect={() => (statusOpen = true)}>
								<SmilePlusIcon /> Set status
							</DropdownMenu.Item>
						{/if}
						{#if profile?.email}
							<DropdownMenu.Item
								onSelect={() => void navigator.clipboard.writeText(profile?.email ?? '')}
							>
								<CopyIcon /> Copy email
							</DropdownMenu.Item>
						{/if}
						<DropdownMenu.Item
							onSelect={() => {
								aside.open = false;
								void goto(
									`${resolve('/(protected)/people')}?tab=people&q=${encodeURIComponent(person.display_name)}`
								);
							}}
						>
							<UsersIcon /> Open in People
						</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>

				{#if editingAbout}
					<Input
						bind:value={about}
						maxlength={280}
						class="h-7 text-[13px]"
						placeholder="Add description…"
						autofocus
						onkeydown={(event: KeyboardEvent) => {
							if (event.key === 'Enter') void saveAbout();
							if (event.key === 'Escape') {
								event.preventDefault();
								editingAbout = false;
							}
						}}
						onblur={() => void saveAbout()}
					/>
				{:else if isMe}
					<Button
						variant="ghost"
						class="h-auto w-fit max-w-full justify-start px-0 text-left text-[13px] font-normal text-ink3 hover:bg-transparent hover:text-ink2"
						onclick={() => {
							about = profile?.description ?? '';
							editingAbout = true;
						}}
					>
						<span class="truncate">{profile?.description ?? 'Add description…'}</span>
					</Button>
				{:else if profile?.description}
					<p class="text-[13px] text-ink2">{profile.description}</p>
				{/if}

				<p class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-ink3">
					<span class="flex items-center gap-1.5">
						<span
							class={cn('size-2 rounded-full', online ? 'bg-ok' : 'border border-ink3')}
							aria-hidden="true"
						></span>
						{online ? 'Online' : lastSeen(live?.last_seen_at ?? profile?.last_seen_at ?? null)}
					</span>
					{#if status !== null}
						<span class="h-3 w-px bg-line" aria-hidden="true"></span>
						<Button
							variant="ghost"
							class="h-auto gap-1 px-0 text-[12.5px] font-normal text-ink2 hover:bg-transparent"
							disabled={!isMe}
							title={statusLine(live ?? null) ?? undefined}
							onclick={() => (statusOpen = true)}
						>
							{#if status.emoji}<Emoji glyph={status.emoji} class="size-4" />{/if}
							<span class="truncate">{status.text ?? ''}</span>
						</Button>
					{:else if isMe}
						<span class="h-3 w-px bg-line" aria-hidden="true"></span>
						<Button
							variant="ghost"
							class="h-auto gap-1 px-0 text-[12.5px] font-normal text-ink3 hover:bg-transparent hover:text-ink2"
							onclick={() => (statusOpen = true)}
						>
							<SmilePlusIcon class="size-3.5" /> Set status
						</Button>
					{/if}
				</p>
			</div>
			<Button
				variant="ghost"
				size="icon-sm"
				class="absolute top-4 right-4 rounded-full bg-hover/60 text-ink2"
				aria-label="Close the profile"
				onclick={() => (aside.open = false)}
			>
				<XIcon />
			</Button>
		</header>

		<nav class="flex gap-5 border-b border-line2 px-5" aria-label="Profile sections">
			<Button
				variant="ghost"
				class={tabClass(tab === 'activity')}
				onclick={() => void openTab('activity')}
			>
				Activity
			</Button>
			<Button
				variant="ghost"
				class={tabClass(tab === 'tasks')}
				onclick={() => void openTab('tasks')}
			>
				Tasks <span class="text-ink3 tnum">({profile?.open_tasks ?? 0})</span>
			</Button>
			<Button
				variant="ghost"
				class={tabClass(tab === 'comments')}
				onclick={() => void openTab('comments')}
			>
				Comments <span class="text-ink3 tnum">({profile?.comments ?? 0})</span>
			</Button>
			<Button
				variant="ghost"
				class={tabClass(tab === 'teams')}
				onclick={() => void openTab('teams')}
			>
				Teams <span class="text-ink3 tnum">({teams.length})</span>
			</Button>
		</nav>

		<div class="min-h-0 flex-1 overflow-y-auto">
			{#if tab === 'activity'}
				<section class="grid gap-3.5 px-5 py-4" aria-label="About">
					{#if isMe}
						<Popover.Root bind:open={timeOffOpen}>
							<Popover.Trigger>
								{#snippet child({ props })}
									<Button
										{...props}
										variant="ghost"
										class="h-auto w-fit justify-start gap-3 px-0 text-[13px] font-normal text-ink2 hover:bg-transparent hover:text-ink"
									>
										<CalendarPlusIcon class="size-4 text-ink3" /> Add time off
									</Button>
								{/snippet}
							</Popover.Trigger>
							<Popover.Content align="start" class="grid w-72 gap-2.5 p-3">
								<p class="text-[13px] font-semibold text-ink">Add time off</p>
								<div class="grid grid-cols-2 gap-2">
									<Input type="date" bind:value={offFrom} aria-label="From" class="h-8" />
									<Input type="date" bind:value={offTo} aria-label="Until" class="h-8" />
								</div>
								<div class="flex flex-wrap gap-1">
									{#each ['vacation', 'sick', 'holiday', 'other'] as const as kind (kind)}
										<Button
											variant={offKind === kind ? 'secondary' : 'ghost'}
											size="sm"
											class="h-7 capitalize"
											onclick={() => (offKind = kind)}
										>
											{kind}
										</Button>
									{/each}
								</div>
								<Button size="sm" disabled={offFrom === ''} onclick={() => void addTimeOff()}>
									Add
								</Button>
							</Popover.Content>
						</Popover.Root>
					{/if}
					{#if profile?.email}
						<a href={`mailto:${profile.email}`} class={cn(infoRow, 'hover:text-ink')}>
							<MailIcon class="size-4 text-ink3" /><span class="truncate">{profile.email}</span>
						</a>
					{/if}
					{#if localTime(profile?.time_zone ?? null, now) !== null}
						<p class={infoRow}>
							<ClockIcon class="size-4 text-ink3" />
							{localTime(profile?.time_zone ?? null, now)} local time
						</p>
					{/if}
					{#if profile !== null}
						<p class={infoRow}>
							<ShieldIcon class="size-4 text-ink3" />
							{ROLE_LABELS[profile.role]}
							{#if profile.account_status !== 'active'}
								<span
									class="rounded bg-warn/15 px-1.5 text-[11px] font-medium text-warn capitalize"
								>
									{profile.account_status}
								</span>
							{/if}
						</p>
					{:else if loading}
						<span class="h-4 w-40 animate-pulse rounded bg-hover"></span>
					{/if}
				</section>

				<section class="border-t border-line2 px-5 pt-4 pb-6" aria-label="Recent activity">
					<h3 class="text-[14px] font-semibold text-ink">Activity</h3>
					{#if loading}
						<div class="mt-3 grid gap-2">
							{#each [0, 1, 2] as index (index)}
								<span class="h-20 animate-pulse rounded-xl bg-hover/60"></span>
							{/each}
						</div>
					{:else if days.length === 0}
						<p class="mt-3 text-[12.5px] text-ink3">No recent activity you can see.</p>
					{/if}
					{#each days as group (group.day)}
						<p class="mt-3 mb-2 text-[12px] text-ink3">{group.day}</p>
						<div class="grid gap-2.5">
							{#each group.cards as card (card.key)}
								{@const first = card.events[0]}
								{#if first !== undefined}
									{@const open = expanded.has(card.key)}
									<article class="overflow-hidden rounded-xl border border-line2 bg-app/40">
										<a
											href={resolve('/(protected)/tasks/[taskId]', { taskId: first.task.id })}
											class="block px-3.5 pt-3 pb-2.5 hover:bg-hover/40"
											onclick={() => (aside.open = false)}
										>
											<span class="flex items-center gap-2 text-[13.5px] font-medium text-ink">
												{#if first.task.is_subtask}<GitBranchIcon
														class="size-3.5 shrink-0 text-ink3"
													/>{:else}<SquareIcon class="size-3 shrink-0 fill-lava2 text-lava2" />{/if}
												<span class="truncate">{first.task.title}</span>
											</span>
											<span class="mt-0.5 block truncate pl-5 text-[11.5px] text-ink3">
												{first.task.space_name} / {first.task.list_name}
											</span>
										</a>
										<ul class="border-t border-line2 bg-card2/30">
											{#each open ? card.events : card.events.slice(0, 1) as event (event.id)}
												<li class="flex items-start gap-2 px-3.5 py-2 text-[12.5px] text-ink2">
													<UserAvatar
														userId={person.user_id}
														name={person.display_name}
														size="xs"
														class="mt-px ring-0"
													/>
													<span class="min-w-0 flex-1">
														{who}
														{#each line(event) as part, index (index)}{#if typeof part === 'string'}{part}{:else}<span
																	class="font-medium text-ink"
																	style:color={part.color ?? undefined}
																>
																	{part.label}
																</span>{/if}{/each}
													</span>
													<time
														class="shrink-0 text-[11.5px] text-ink3 tnum"
														datetime={event.occurred_at}
													>
														{ago(event.occurred_at, now.getTime())}
													</time>
												</li>
											{/each}
										</ul>
										{#if card.events.length > 1}
											<Button
												variant="ghost"
												class="h-8 w-full justify-start gap-1.5 rounded-none border-t border-line2 px-3.5 text-[12px] font-normal text-ink3"
												onclick={() => {
													if (open) expanded.delete(card.key);
													else expanded.add(card.key);
												}}
											>
												<ChevronRightIcon
													class={cn('size-3.5 transition-transform', open && 'rotate-90')}
												/>
												{open ? 'Show less' : `${card.events.length - 1} more updates`}
											</Button>
										{/if}
									</article>
								{/if}
							{/each}
						</div>
					{/each}
				</section>
			{:else if tab === 'tasks'}
				<section class="grid gap-3 px-5 py-4" aria-label="Open tasks">
					{#if source?.filter !== undefined}
						<Button
							variant={filtering ? 'secondary' : 'outline'}
							size="sm"
							class="w-fit text-ink2"
							aria-pressed={filtering}
							onclick={() => source.filter?.toggle(person.user_id)}
						>
							{#if filtering}<CheckIcon /> Showing their tasks in {source.label}{:else}<FilterIcon
								/> Show only theirs on this page{/if}
						</Button>
					{/if}
					{#if tasks === null}
						<span class="h-24 animate-pulse rounded-xl bg-hover/60"></span>
					{:else}
						<ul class="grid overflow-hidden rounded-xl border border-line2">
							{#each tasks as task (task.id)}
								<li class="border-b border-line2 last:border-b-0">
									<a
										href={resolve('/(protected)/tasks/[taskId]', { taskId: task.id })}
										class="flex items-center gap-2.5 px-3 py-2.5 text-[13px] hover:bg-hover/50"
										onclick={() => (aside.open = false)}
									>
										<StatusIcon
											category={asCategory(task.status_category)}
											color={task.status_color}
											class="size-3.5 shrink-0"
											label={task.status_name}
										/>
										<span class="grid min-w-0 flex-1">
											<span class="truncate text-ink">{task.title}</span>
											<span class="truncate text-[11.5px] text-ink3">
												{task.space_name} / {task.list_name}
											</span>
										</span>
										<span class="shrink-0 text-[11.5px] text-ink3 tnum">{task.key}</span>
									</a>
								</li>
							{:else}
								<li class="px-3 py-8 text-center text-[12.5px] text-ink3">No open tasks.</li>
							{/each}
						</ul>
					{/if}
				</section>
			{:else if tab === 'comments'}
				<section class="grid gap-2.5 px-5 py-4" aria-label="Comments">
					{#if comments === null}
						<span class="h-24 animate-pulse rounded-xl bg-hover/60"></span>
					{:else}
						{#each comments as comment (comment.id)}
							<a
								href={resolve('/(protected)/tasks/[taskId]', { taskId: comment.task.id })}
								class="grid gap-1.5 rounded-xl border border-line2 bg-app/40 px-3.5 py-3 hover:bg-hover/40"
								onclick={() => (aside.open = false)}
							>
								<span class="flex items-center justify-between gap-3 text-[12px] text-ink3">
									<span class="truncate">
										<span class="font-medium text-ink2">{comment.task.title}</span> · {comment.task
											.key}
									</span>
									<time class="shrink-0 tnum" datetime={comment.created_at}>
										{ago(comment.created_at, now.getTime())}
									</time>
								</span>
								<span class="line-clamp-3 text-[13px] text-ink" use:markdownHtml={comment.body}
								></span>
							</a>
						{:else}
							<p class="py-8 text-center text-[12.5px] text-ink3">No comments you can see.</p>
						{/each}
					{/if}
				</section>
			{:else}
				<section class="flex flex-wrap gap-1.5 px-5 py-4" aria-label="Teams">
					{#each teams as team (team.id)}
						<span
							class="inline-flex h-7 items-center gap-1.5 rounded-lg border border-line bg-app pr-2.5 pl-1 text-[12.5px] text-ink2"
						>
							<TeamBadge name={team.name} color={team.color} size="sm" />
							{team.name}
						</span>
					{:else}
						<span class="text-[12.5px] text-ink3">Not in a team yet</span>
					{/each}
				</section>
			{/if}
		</div>
	</aside>
	{#if isMe}<SetStatusDialog bind:open={statusOpen} />{/if}
{/if}
