<script lang="ts">
	import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
	import ShieldIcon from '@lucide/svelte/icons/shield';
	import TimerIcon from '@lucide/svelte/icons/timer';
	import type { PageProps } from './$types';
	import { invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { bucketTasks, formatSeconds, isOpen } from '#lib/features/my-work/my-work.js';
	import TodoLists from '#lib/features/my-work/TodoLists.svelte';
	import WeekTime from '#lib/features/my-work/WeekTime.svelte';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const me = $derived(user.me);
	const firstName = $derived(me?.display_name.split(' ')[0] ?? '');
	const spaceName = $derived(new Map(data.spaces.map((space) => [space.id, space.name] as const)));
	const listName = $derived(
		new Map(
			data.spaces.flatMap((space) =>
				[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map(
					(list) => [list.id, list.name] as const
				)
			)
		)
	);
	const buckets = $derived(bucketTasks(data.tasks, data.today));
	const open = $derived(data.tasks.filter(isOpen));
	const overdue = $derived(buckets.find((bucket) => bucket.id === 'overdue')?.tasks.length ?? 0);
	const dueToday = $derived(buckets.find((bucket) => bucket.id === 'today')?.tasks.length ?? 0);
	const finished = $derived(data.tasks.length - open.length);
	const weekSeconds = $derived(
		(data.totals?.days ?? []).reduce((sum, day) => sum + day.seconds, 0)
	);
	const activeSprints = $derived(
		data.spaces.flatMap((space) =>
			[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].flatMap((list) =>
				list.sprints
					.filter((sprint) => sprint.status === 'active')
					.map((sprint) => ({ ...sprint, listName: list.name, spaceName: space.name }))
			)
		)
	);
	const greeting = $derived.by(() => {
		const hour = new Date().getHours();

		return hour < 12 ? 'Good morning' : hour < 18 ? 'Good afternoon' : 'Good evening';
	});
	const reload = () => invalidate('my-work');
</script>

<svelte:head><title>My Work · Lava Up</title></svelte:head>

{#if me !== null}
	<div class="mx-auto flex max-w-[1180px] flex-col gap-6 px-6 py-6">
		<header class="flex flex-wrap items-end justify-between gap-3">
			<div>
				<p class="text-[11px] font-semibold tracking-[0.04em] text-ink2 uppercase">My Work</p>
				<h1 class="mt-1 text-[20px] font-semibold text-ink">{greeting}, {firstName}</h1>
			</div>
			{#if !me.two_factor_enabled}
				<a
					href={resolve('/(protected)/settings/account')}
					class="inline-flex items-center gap-1.5 rounded-full bg-warn/10 px-3 py-1 text-[12px] font-medium text-warn hover:bg-warn/15"
				>
					<ShieldIcon class="size-3.5" /> Turn on two-factor sign-in
				</a>
			{:else}
				<Badge variant="secondary"><ShieldCheckIcon class="text-ok" /> Two-factor on</Badge>
			{/if}
		</header>

		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
			{@render stat(CircleAlertIcon, 'text-red-500', String(overdue), 'overdue')}
			{@render stat(CircleAlertIcon, 'text-warn', String(dueToday), 'due today')}
			{@render stat(CircleCheckIcon, 'text-ok', String(open.length), 'open tasks assigned to you')}
			{@render stat(TimerIcon, 'text-info', formatSeconds(weekSeconds), 'tracked this week')}
		</div>

		<div class="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_380px]">
			<Card.Root class="border-line bg-card2/60">
				<Card.Header>
					<Card.Title class="text-[14px]">Assigned to me</Card.Title>
					<Card.Description>
						Open tasks by due date. {finished > 0
							? `${String(finished)} finished tasks hidden.`
							: ''}
					</Card.Description>
				</Card.Header>
				<Card.Content class="px-0">
					{#if buckets.length === 0}
						<p class="border-t border-line2 px-4 py-10 text-center text-[13px] text-ink3">
							Nothing assigned to you is open. Enjoy the calm.
						</p>
					{:else}
						<Tabs.Root value={buckets[0]?.id ?? 'none'}>
							<Tabs.List class="mx-4 mb-2">
								{#each buckets as bucket (bucket.id)}
									<Tabs.Trigger value={bucket.id} class="gap-1.5 text-[12.5px]">
										{bucket.label}
										<span
											class={cn(
												'rounded-full px-1.5 text-[11px] tnum',
												bucket.id === 'overdue' ? 'bg-red-500/15 text-red-600' : 'bg-card2'
											)}
										>
											{bucket.tasks.length}
										</span>
									</Tabs.Trigger>
								{/each}
							</Tabs.List>
							{#each buckets as bucket (bucket.id)}
								<Tabs.Content value={bucket.id}>
									<ul class="divide-y divide-line2 border-t border-line2">
										{#each bucket.tasks as task (task.id)}
											<li>
												<a
													href={resolve('/(protected)/tasks/[taskId]', { taskId: task.id })}
													class="flex h-[42px] items-center gap-2.5 px-4 text-[13px] hover:bg-hover/50"
												>
													<StatusIcon
														category={task.status.category}
														color={task.status.color}
														class="size-3.5"
														label={task.status.name}
													/>
													<span class="font-mono text-[11.5px] text-ink3">{task.key}</span>
													<span class="truncate font-medium text-ink">{task.title}</span>
													<span class="hidden truncate text-[12px] text-ink3 md:inline">
														{spaceName.get(task.workspace_id) ?? ''}
														{listName.has(task.group_id)
															? `/ ${listName.get(task.group_id) ?? ''}`
															: ''}
													</span>
													<span class="ml-auto flex shrink-0 items-center gap-3">
														<PriorityIcon
															priority={task.priority}
															showLabel={false}
															class="size-3.5"
														/>
														{#if task.due_date !== null}
															<span
																class={cn(
																	'w-14 text-right text-[12px] tnum',
																	bucket.id === 'overdue'
																		? 'text-red-600 dark:text-red-400'
																		: bucket.id === 'today'
																			? 'text-warn'
																			: 'text-ink2'
																)}
															>
																{formatDay(task.due_date.slice(0, 10))}
															</span>
														{/if}
													</span>
												</a>
											</li>
										{/each}
									</ul>
								</Tabs.Content>
							{/each}
						</Tabs.Root>
					{/if}
				</Card.Content>
			</Card.Root>

			<div class="flex flex-col gap-6">
				<WeekTime
					totals={data.totals}
					entries={data.entries}
					weekFrom={data.weekFrom}
					today={data.today}
				/>
				<Card.Root class="border-line bg-card2/60">
					<Card.Header>
						<Card.Title class="text-[14px]">Active sprints</Card.Title>
						<Card.Description>Jump into the sprint you are working on.</Card.Description>
					</Card.Header>
					<Card.Content class="px-0">
						<ul class="divide-y divide-line2 border-t border-line2">
							{#each activeSprints as sprint (sprint.id)}
								<li>
									<a
										href={resolve('/(protected)/sprints/[sprintId]', { sprintId: sprint.id })}
										class="flex h-[42px] items-center gap-2.5 px-4 text-[13px] hover:bg-hover/50"
									>
										<StatusIcon category="active" class="size-3.5" />
										<span class="truncate font-medium text-ink">{sprint.name}</span>
										<span class="truncate text-ink3">{sprint.listName}</span>
										<span class="ml-auto text-ink2 tnum">{sprint.taskCount}</span>
									</a>
								</li>
							{:else}
								<li class="px-4 py-6 text-center text-[13px] text-ink3">
									No sprint is running right now.
								</li>
							{/each}
						</ul>
					</Card.Content>
				</Card.Root>
			</div>
		</div>

		<TodoLists
			todos={data.todos}
			templates={data.todoTemplates}
			spaces={data.spaces.map((space) => ({ id: space.id, name: space.name }))}
			onChanged={reload}
		/>
	</div>
{/if}

{#snippet stat(Icon: typeof ShieldIcon, tone: string, value: string, label: string)}
	<Card.Root size="sm" class="flex-row items-center gap-3 bg-card2/60 px-4 ring-line">
		<Icon class={`size-5 shrink-0 ${tone}`} />
		<div>
			<div class="text-[18px] leading-tight font-semibold text-ink tnum">{value}</div>
			<div class="text-[12px] text-ink2">{label}</div>
		</div>
	</Card.Root>
{/snippet}
