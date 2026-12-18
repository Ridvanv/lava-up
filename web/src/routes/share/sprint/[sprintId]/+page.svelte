<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import CrownIcon from '@lucide/svelte/icons/crown';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import GitForkIcon from '@lucide/svelte/icons/git-fork';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import TargetIcon from '@lucide/svelte/icons/target';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { SvelteSet } from 'svelte/reactivity';
	import { BrandMark } from '#lib/components/custom/brand-mark/index.js';
	import { PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import {
		dueTone,
		formatDay,
		formatRange,
		groupByStatus,
		sumPoints
	} from '#lib/features/sprints/sprint-list.js';
	import { tint } from '#lib/features/tasks/components/task-page/fields/field-classes.js';
	import { PROSE } from '#lib/features/tasks/components/task-page/prose-classes.js';
	import { markdownHtml } from '#lib/features/tasks/markdown-html.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// A shared sprint, read-only: what it is (dates, lead, goal), how far along it is, and its tasks by
	// status with their subtasks nested under them (like the sprint List). One column that reflows from
	// phone to desktop; nothing scrolls sideways (a row's details wrap under its title instead).
	let { data }: PageProps = $props();

	const shared = $derived(data.shared);
	const sprint = $derived(shared.sprint);
	/** Top-level tasks: what the sprint plans. Subtasks hang under them. */
	const tasks = $derived(shared.tasks.filter((task) => task.parent_task_id === null));
	/** Subtasks per parent id, in the order the sprint lists them. */
	const childrenOf = $derived(
		shared.tasks.reduce<Record<string, TaskResponse[]>>((all, task) => {
			if (task.parent_task_id !== null)
				all[task.parent_task_id] = [...(all[task.parent_task_id] ?? []), task];

			return all;
		}, {})
	);
	const parentIds = $derived(Object.keys(childrenOf));
	const groups = $derived(groupByStatus(shared.statuses, tasks));

	const STATE = {
		planned: { label: 'Planned', dot: 'bg-ink3' },
		active: { label: 'In progress', dot: 'bg-info' },
		completed: { label: 'Completed', dot: 'bg-ok' }
	} as const;
	const state = $derived(STATE[sprint.status]);

	const done = $derived(tasks.filter((task) => task.status.category === 'completed'));
	const totalPoints = $derived(sumPoints(tasks));
	const donePoints = $derived(sumPoints(done));
	const progress = $derived(
		totalPoints > 0
			? Math.round((donePoints / totalPoints) * 100)
			: tasks.length > 0
				? Math.round((done.length / tasks.length) * 100)
				: 0
	);

	const DAY = 86_400_000;
	const days = (from: string, to: string) =>
		Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / DAY);
	const timeline = $derived.by(() => {
		const length = days(sprint.start_date, sprint.end_date) + 1;

		if (sprint.status === 'completed')
			return { value: 'Done', caption: `${String(length)}-day sprint` };
		if (data.today < sprint.start_date)
			return { value: String(days(data.today, sprint.start_date)), caption: 'days until start' };
		const left = Math.max(0, days(data.today, sprint.end_date));

		return { value: String(left), caption: left === 1 ? 'day left' : 'days left' };
	});
	const stats = $derived([
		{ value: `${String(progress)}%`, of: null, caption: 'Complete' },
		{ value: String(done.length), of: String(tasks.length), caption: 'Tasks done' },
		{ value: String(donePoints), of: String(totalPoints), caption: 'Points done' },
		{ value: timeline.value, of: null, caption: timeline.caption }
	]);

	const collapsedGroups = new SvelteSet<string>();
	const openTasks = new SvelteSet<string>();
	const toggleIn = (set: SvelteSet<string>, id: string) =>
		set.has(id) ? set.delete(id) : set.add(id);
	const allOpen = $derived(parentIds.every((id) => openTasks.has(id)));
	function toggleAll(): void {
		if (allOpen) openTasks.clear();
		else for (const id of parentIds) openTasks.add(id);
	}

	const dueClass = (task: TaskResponse) => {
		const tone = dueTone(task.due_date, data.today, task.status.category === 'completed');

		return tone === 'overdue' ? 'text-bad' : tone === 'today' ? 'text-warn' : 'text-ink2';
	};
	const label = 'text-[11px] font-medium tracking-[0.06em] text-ink3 uppercase';
</script>

<svelte:head><title>{sprint.name} · {shared.group_name} — Lava Up</title></svelte:head>

{#snippet taskRow(task: TaskResponse, depth: number)}
	{@const subtasks = childrenOf[task.id] ?? []}
	{@const open = openTasks.has(task.id)}
	<li class="border-t border-line2 first:border-t-0">
		<div
			class="flex flex-col gap-2 py-3 pr-4 lg:flex-row lg:items-center lg:gap-6"
			style={`padding-left: ${String(16 + depth * 24)}px`}
		>
			<div class="flex min-w-0 items-center gap-2 lg:flex-1">
				<span class="flex w-5 shrink-0 justify-center">
					{#if subtasks.length > 0}
						<Button
							variant="ghost"
							class="size-5 min-w-0 rounded p-0 text-ink3 hover:bg-hover hover:text-ink"
							aria-expanded={open}
							aria-label={open ? `Hide subtasks of ${task.key}` : `Show subtasks of ${task.key}`}
							onclick={() => toggleIn(openTasks, task.id)}
						>
							<ChevronRightIcon class={cn('size-3.5 transition-transform', open && 'rotate-90')} />
						</Button>
					{/if}
				</span>
				<StatusIcon
					category={task.status.category}
					color={task.status.color}
					class="size-4 shrink-0"
					label={task.status.name}
				/>
				<span class="min-w-0 text-[13.5px] break-words text-ink">{task.title}</span>
				{#if subtasks.length > 0}
					<Button
						variant="ghost"
						class={cn(
							'h-5 min-w-0 shrink-0 gap-0.5 rounded px-1 text-[11.5px] font-normal text-ink3 tnum hover:bg-hover hover:text-ink',
							open && 'bg-hover text-ink2'
						)}
						aria-label={`${String(subtasks.length)} subtasks of ${task.key}`}
						onclick={() => toggleIn(openTasks, task.id)}
					>
						<GitForkIcon class="size-3" />{subtasks.length}
					</Button>
				{/if}
			</div>
			<div
				class="flex flex-wrap items-center gap-x-4 gap-y-2 pl-7 text-[12.5px] lg:shrink-0 lg:flex-nowrap lg:justify-end lg:pl-0"
			>
				<span class="text-ink3 tnum">{task.key}</span>
				{#each task.tags as tag (tag.id)}
					<span class="rounded px-1.5 py-px text-[11.5px]" style={tint(tag.color)}>{tag.name}</span>
				{/each}
				{#if task.priority !== null}<PriorityIcon priority={task.priority} />{/if}
				{#if task.due_date !== null}
					<span class={cn('inline-flex items-center gap-1 tnum', dueClass(task))}>
						<CalendarIcon class="size-3.5" />{formatDay(task.due_date)}
					</span>
				{/if}
				{#if task.story_points !== null}
					<span class="inline-flex items-center gap-1 text-ink2 tnum">
						<HexagonIcon class="size-3.5" />{task.story_points}
					</span>
				{/if}
				{#if task.assignees.length > 0}
					<span class="flex -space-x-1.5">
						{#each task.assignees as person (person.user_id)}
							<UserAvatar userId={person.user_id} name={person.display_name} />
						{/each}
					</span>
				{/if}
			</div>
		</div>
		{#if open}
			<ul class="border-t border-line2 bg-app/40">
				{#each subtasks as subtask (subtask.id)}
					{@render taskRow(subtask, depth + 1)}
				{/each}
			</ul>
		{/if}
	</li>
{/snippet}

<div class="min-h-dvh overflow-x-hidden bg-app">
	<header
		class="sticky top-0 z-10 flex h-14 items-center gap-3 border-b border-line2 bg-app/90 px-4 backdrop-blur sm:px-8"
	>
		<BrandMark size="sm" />
		<span class="min-w-0 truncate text-[13px] text-ink3">
			{shared.workspace_name} / {shared.group_name}
		</span>
		<span class="ml-auto inline-flex shrink-0 items-center gap-1.5 text-[12px] text-ink3">
			<EyeIcon class="size-3.5" /><span class="hidden sm:inline">Shared with you ·</span> view only
		</span>
	</header>

	<main class="mx-auto flex w-full max-w-[960px] flex-col gap-10 px-4 pt-8 pb-16 sm:px-8 sm:pt-12">
		<!-- Hero: status, name, dates and lead, goal. -->
		<section class="flex flex-col gap-5">
			<div class="flex flex-col gap-3">
				<span
					class="inline-flex w-fit items-center gap-1.5 rounded-full border border-line px-2.5 py-1 text-[12px] font-medium text-ink2"
				>
					<span class={cn('size-2 rounded-full', state.dot)}></span>{state.label}
				</span>
				<h1 class="text-[26px] leading-tight font-semibold break-words text-ink sm:text-[32px]">
					{sprint.name}
				</h1>
			</div>
			<div class="flex flex-wrap items-center gap-x-6 gap-y-3 text-[13px] text-ink2">
				<span class="inline-flex items-center gap-2 tnum">
					<CalendarIcon class="size-4 text-ink3" />{formatRange(sprint.start_date, sprint.end_date)}
				</span>
				{#if sprint.lead !== null}
					<span class="inline-flex min-w-0 items-center gap-2">
						<CrownIcon class="size-4 shrink-0 fill-warn/30 text-warn" aria-label="Sprint lead" />
						<UserAvatar userId={sprint.lead.user_id} name={sprint.lead.display_name} size="sm" />
						<span class="truncate text-ink">{sprint.lead.display_name}</span>
						<span class="text-ink3">Lead</span>
					</span>
				{/if}
			</div>
			{#if sprint.goal !== null && sprint.goal.trim() !== ''}
				<div class="flex flex-col gap-2 rounded-xl border border-line2 bg-panel p-5">
					<h2 class={cn(label, 'flex items-center gap-1.5')}>
						<TargetIcon class="size-3.5" /> Sprint goal
					</h2>
					<div
						class={cn(PROSE, '[&>:first-child]:mt-0 [&>:last-child]:mb-0')}
						use:markdownHtml={sprint.goal}
					></div>
				</div>
			{/if}
		</section>

		<!-- Progress at a glance: two columns on phones, four from tablets up. -->
		<section aria-label="Progress" class="flex flex-col gap-4">
			<h2 class={label}>Progress</h2>
			<div class="grid grid-cols-2 gap-3 md:grid-cols-4">
				{#each stats as stat (stat.caption)}
					<div class="flex flex-col gap-1 rounded-xl border border-line2 bg-panel p-4">
						<p class="text-[24px] leading-none font-semibold text-ink tnum">
							{stat.value}{#if stat.of !== null}<span class="text-[15px] font-normal text-ink3">
									/{stat.of}
								</span>{/if}
						</p>
						<p class="text-[12px] text-ink3">{stat.caption}</p>
					</div>
				{/each}
			</div>
			<div
				class="h-2 overflow-hidden rounded-full bg-hover"
				role="progressbar"
				aria-label="Sprint progress"
				aria-valuemin={0}
				aria-valuemax={100}
				aria-valuenow={progress}
			>
				<div class="h-full rounded-full bg-ok" style={`width: ${String(progress)}%`}></div>
			</div>
		</section>

		<!-- Tasks by status, subtasks nested under their parent. -->
		<section aria-label="Tasks" class="flex flex-col gap-4">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<h2 class={label}>Tasks</h2>
				{#if parentIds.length > 0}
					<Button variant="ghost" size="sm" class="h-7 text-ink2" onclick={toggleAll}>
						<GitForkIcon class="size-3.5" />{allOpen ? 'Hide subtasks' : 'Show subtasks'}
					</Button>
				{/if}
			</div>
			<div class="flex flex-col gap-3">
				{#each groups as group (group.status.id)}
					{@const open = !collapsedGroups.has(group.status.id)}
					<Card.Root class="gap-0 overflow-hidden bg-panel py-0 ring-line">
						<Button
							variant="ghost"
							class="h-auto w-full justify-start gap-2.5 rounded-none px-4 py-3 text-left font-normal hover:bg-hover/40"
							aria-expanded={open}
							onclick={() => toggleIn(collapsedGroups, group.status.id)}
						>
							<ChevronDownIcon
								class={cn('size-4 shrink-0 text-ink3 transition-transform', !open && '-rotate-90')}
							/>
							<span
								class="rounded px-2 py-0.5 text-[11.5px] font-semibold uppercase"
								style={tint(group.status.color)}
							>
								{group.status.name}
							</span>
							<span class="text-[12.5px] text-ink3 tnum">
								{group.tasks.length} · {sumPoints(group.tasks)} pts
							</span>
						</Button>
						{#if open}
							<ul class="border-t border-line2">
								{#each group.tasks as task (task.id)}
									{@render taskRow(task, 0)}
								{/each}
							</ul>
						{/if}
					</Card.Root>
				{:else}
					<p
						class="rounded-xl border border-dashed border-line px-4 py-10 text-center text-[13px] text-ink3"
					>
						This sprint has no tasks yet.
					</p>
				{/each}
			</div>
		</section>

		<footer
			class="flex flex-wrap items-center justify-center gap-2 border-t border-line2 pt-6 text-[12px] text-ink3"
		>
			<BrandMark size="sm" /> Shared from Lava Up · read-only, stays up to date as the team works
		</footer>
	</main>
</div>
