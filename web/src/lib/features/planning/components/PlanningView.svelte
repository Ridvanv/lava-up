<script lang="ts">
	import CalendarRangeIcon from '@lucide/svelte/icons/calendar-range';
	import GaugeIcon from '@lucide/svelte/icons/gauge';
	import ListIcon from '@lucide/svelte/icons/list';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import XIcon from '@lucide/svelte/icons/x';
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import PlanningCapacity from '#lib/features/planning/components/PlanningCapacity.svelte';
	import PlanningMonthGroup from '#lib/features/planning/components/PlanningMonthGroup.svelte';
	import PlanSprintDialog from '#lib/features/planning/components/PlanSprintDialog.svelte';
	import PrepListsSheet from '#lib/features/planning/components/PrepListsSheet.svelte';
	import PrepSprintDialog from '#lib/features/planning/components/PrepSprintDialog.svelte';
	import FolderPlusIcon from '@lucide/svelte/icons/folder-plus';
	import RocketIcon from '@lucide/svelte/icons/rocket';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import {
		addMonths,
		formatEuro,
		formatMinutes,
		groupByMonth,
		monthOf,
		monthRange
	} from '#lib/features/planning/planning.js';
	import { numberValue, PlanningState } from '#lib/features/planning/planning-state.svelte.js';
	import { todayIso } from '#lib/features/sprints/sprint-list.js';
	import { setTaskActions, TaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { gridMinWidth } from '#lib/features/sprints/components/list-grid.js';
	import { cn } from '#lib/utils.js';
	import type { FieldResponse, PlanningResponse, StatusResponse } from '@lavaup/sdk/rest';

	type Props = {
		space: { name: string };
		initial: PlanningResponse;
		/** The search the server narrowed `initial` to (`''`: none). */
		query: string;
		statuses: StatusResponse[];
		fields: FieldResponse[];
		/** Every space with its projects, for planning sprints into them. */
		spaces: readonly SpaceNode[];
	};
	let { space, initial, query, statuses, fields, spaces }: Props = $props();

	const user = getUserProvider();
	let prepOpen = $state(false);
	let prepListsOpen = $state(false);
	let projectOpen = $state(false);
	let planOpen = $state(false);

	// A row's Plan button sets `planning.toPlan`; the dialog clears it when closed.
	$effect(() => {
		if (planning.toPlan !== null) planOpen = true;
	});
	$effect(() => {
		if (!planOpen) planning.toPlan = null;
	});

	const app = getAppProvider();
	const shell = getShellState();
	const currentMonth = monthOf(todayIso());
	const planning = untrack(() => new PlanningState(app, initial, statuses, fields));
	// Rows reuse the shared status and assignee cells, which edit through TaskActions.
	setTaskActions(new TaskActions(app, planning, null));

	// Navigation back to this page (or a refresh) brings new load data: re-seed from it.
	$effect(() => {
		const next = { initial, statuses, fields };

		untrack(() => planning.hydrate(next.initial, next.statuses, next.fields));
	});

	const view = $derived(page.url.searchParams.get('view') === 'capacity' ? 'capacity' : 'month');

	// Search runs on the server: typing updates `?q=` (debounced) and the load refetches the tasks.
	let draft = $state(untrack(() => query));
	let searchInput = $state<HTMLInputElement | null>(null);
	let searchTimer: ReturnType<typeof setTimeout> | undefined;
	const searching = $derived(query !== '');
	const searchPending = $derived(
		draft.trim() !== query ||
			(navigating.to !== null && navigating.to.url.pathname === page.url.pathname)
	);

	// Follow the URL when it changes elsewhere (a view tab, back/forward), but never overwrite
	// what is being typed.
	$effect(() => {
		const next = query;

		if (untrack(() => document.activeElement !== searchInput)) draft = next;
	});

	function search(text: string, delay = 250): void {
		draft = text;
		clearTimeout(searchTimer);
		searchTimer = setTimeout(() => {
			const url = new URL(page.url.href);
			const trimmed = text.trim();

			if (trimmed === (url.searchParams.get('q') ?? '').trim()) return;
			if (trimmed === '') url.searchParams.delete('q');
			else url.searchParams.set('q', trimmed);
			void goto(url, { reset: false, replace: true });
		}, delay);
	}

	$effect(() => () => clearTimeout(searchTimer));
	/** Every month from the first planned one (or this month) up to two months ahead stays visible. */
	const shownMonths = $derived.by(() => {
		const planned = planning.items
			.map((item) => item.planned_month)
			.filter((month): month is string => month !== null)
			.sort();
		const first = planned[0] !== undefined && planned[0] < currentMonth ? planned[0] : currentMonth;
		const last = addMonths(currentMonth, 2);
		const count =
			(Number(last.slice(0, 4)) - Number(first.slice(0, 4))) * 12 +
			Number(last.slice(5, 7)) -
			Number(first.slice(5, 7)) +
			1;

		return monthRange(first, count);
	});
	// While searching only months with a match are shown.
	const groups = $derived(groupByMonth(planning.items, searching ? [] : shownMonths));
	const moveTargets = $derived([
		...new Set([...shownMonths, ...monthRange(addMonths(currentMonth, 3), 3)])
	]);
	// Fixed columns stay narrow enough that the table fits beside the sidebar on a laptop
	// screen; the name takes the rest. Below that the list scrolls sideways.
	const grid = $derived(
		[
			'40px',
			'minmax(200px,1fr)',
			'150px',
			'110px',
			'120px',
			'120px',
			...planning.numberFields.map(() => '110px'),
			'120px',
			'40px'
		].join(' ')
	);
	// Row padding (8px), the table border (2px) and the side padding (2 × 24px).
	const minWidth = $derived(gridMinWidth(grid, 58));
	const totals = $derived.by(() => {
		return {
			tracked: planning.items.reduce((sum, item) => sum + item.tracked_seconds, 0) / 60,
			estimate: planning.items.reduce((sum, item) => sum + item.estimate_minutes, 0),
			numbers: planning.numberFields.map((field) => ({
				name: field.name,
				sum: planning.items.reduce((sum, item) => sum + (numberValue(item.task, field.id) ?? 0), 0)
			}))
		};
	});

	function addTask(): void {
		if (view !== 'month') void goto('?');
		planning.addingIn = currentMonth;
		if (planning.isCollapsed(currentMonth)) planning.toggleCollapsed(currentMonth);
	}

	$effect(() => {
		shell.createTask = addTask;

		return () => (shell.createTask = null);
	});

	const tab = 'flex h-10 shrink-0 items-center gap-1.5 px-2.5 text-[13.5px]';
	const views = [
		{ id: 'month', label: 'Month', href: '?', icon: ListIcon, tone: 'text-lava2' },
		{ id: 'capacity', label: 'Capacity', href: '?view=capacity', icon: GaugeIcon, tone: 'text-ok' }
	] as const;
</script>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex flex-wrap items-center gap-x-3 gap-y-2 px-6 pt-3">
		<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
			<span
				class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
				aria-hidden="true"
			>
				{space.name.slice(0, 1).toUpperCase()}
			</span>
			<span class="truncate text-ink2">{space.name}</span>
			<span class="text-ink3">/</span>
			<CalendarRangeIcon class="size-4 text-lava2" />
			<h1 class="truncate text-[15px] font-semibold text-ink" aria-current="page">Planning</h1>
		</nav>
		<div class="flex flex-wrap items-center gap-2 text-[13px] text-ink2 tnum">
			<span>{planning.items.length} {searching ? 'matching' : 'tasks'}</span>
			<span class="text-ink3">·</span>
			<span>Tracked {formatMinutes(totals.tracked)}</span>
			<span class="text-ink3">·</span>
			<span>Estimated {formatMinutes(totals.estimate)}</span>
			{#each totals.numbers as number (number.name)}
				<span class="text-ink3">·</span>
				<span>{number.name} {formatEuro(number.sum)}</span>
			{/each}
		</div>
	</header>

	<nav
		aria-label="Views"
		class="mt-2 flex flex-wrap items-center gap-x-1 border-b border-line2 px-6"
	>
		{#each views as item (item.id)}
			{@const active = item.id === view}
			<a
				href={item.href}
				aria-current={active ? 'page' : undefined}
				class={cn(
					tab,
					active
						? 'font-medium text-ink shadow-[inset_0_-2px_0_var(--color-lava2)]'
						: 'text-ink2 hover:text-ink'
				)}
			>
				<span
					class={cn('flex items-center gap-1.5 rounded-md px-1.5 py-1', active && 'bg-lava/15')}
				>
					<item.icon class={cn('size-4', item.tone)} />
					{item.label}
				</span>
			</a>
		{/each}
		<div class="ml-auto py-1.5">
			<div class="flex flex-wrap items-center justify-end gap-2">
				{#if view === 'month'}
					<label
						class="flex h-7 w-44 items-center gap-2 rounded-md border border-line bg-app px-2.5 text-ink3 focus-within:border-lava2/60 xl:w-56"
					>
						<SearchIcon class={cn('size-3.5 shrink-0', searchPending && 'animate-pulse')} />
						<span class="sr-only">Search planning</span>
						<input
							bind:this={searchInput}
							value={draft}
							type="search"
							placeholder="Search planning"
							class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3 [&::-webkit-search-cancel-button]:hidden"
							oninput={(event) => search(event.currentTarget.value)}
							onkeydown={(event) => {
								if (event.key === 'Escape' && draft !== '') {
									event.preventDefault();
									search('', 0);
								} else if (event.key === 'Enter') search(draft, 0);
							}}
						/>
						{#if draft !== ''}
							<Button
								variant="ghost"
								size="icon-sm"
								class="-mr-1 size-5 shrink-0 rounded text-ink3 hover:bg-hover hover:text-ink"
								aria-label="Clear search"
								onclick={() => {
									search('', 0);
									searchInput?.focus();
								}}
							>
								<XIcon class="size-3.5" />
							</Button>
						{/if}
					</label>
				{/if}
				{#if user.can('groups.manage')}
					<Button size="sm" variant="outline" onclick={() => (projectOpen = true)}>
						<FolderPlusIcon /> Project
					</Button>
				{/if}
				{#if user.can('sprints.manage')}
					<Button
						size="sm"
						variant="ghost"
						class="text-ink2"
						onclick={() => (prepListsOpen = true)}
					>
						<ListChecksIcon /> Prep lists
					</Button>
				{/if}
				<Button size="sm" variant="outline" onclick={() => (prepOpen = true)}>
					<RocketIcon /> Sprint
				</Button>
				<Button size="sm" onclick={addTask}><PlusIcon /> Task</Button>
			</div>
		</div>
	</nav>

	{#if view === 'capacity'}
		<PlanningCapacity {planning} {currentMonth} />
	{:else}
		<div
			class={cn(
				'min-h-0 flex-1 overflow-auto pb-10 transition-opacity',
				searchPending && 'opacity-60'
			)}
			aria-busy={searchPending}
		>
			<!-- Padding inside the scrolled content: pinned columns then stick to the very edge. -->
			<div class="px-6" style:min-width={`${String(minWidth)}px`}>
				{#each groups as group (group.month ?? 'none')}
					<PlanningMonthGroup {group} {planning} {grid} months={moveTargets} />
				{:else}
					<p class="py-10 text-center text-[12.5px] text-ink3">
						No task matches “{query}”.
					</p>
				{/each}
			</div>
		</div>
	{/if}
</div>

<PrepSprintDialog
	bind:open={prepOpen}
	{planning}
	{spaces}
	months={moveTargets}
	month={addMonths(currentMonth, 1)}
	onManageLists={user.can('sprints.manage')
		? () => {
				prepOpen = false;
				prepListsOpen = true;
			}
		: undefined}
/>
<PrepListsSheet bind:open={prepListsOpen} {spaces} />
<PlanSprintDialog bind:open={projectOpen} item={null} {spaces} {planning} />
<PlanSprintDialog bind:open={planOpen} item={planning.toPlan} {spaces} {planning} />
