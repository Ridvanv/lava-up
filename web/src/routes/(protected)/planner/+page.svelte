<script lang="ts">
	import CalendarClockIcon from '@lucide/svelte/icons/calendar-clock';
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
	import ChevronsLeftIcon from '@lucide/svelte/icons/chevrons-left';
	import ChevronsRightIcon from '@lucide/svelte/icons/chevrons-right';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import PalmtreeIcon from '@lucide/svelte/icons/tree-palm';
	import SearchIcon from '@lucide/svelte/icons/search';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import { parseDate, type DateValue } from '@internationalized/date';
	import type { PlannerMemberResponse, PlannerTaskResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { SvelteMap } from 'svelte/reactivity';
	import { goto, invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { addDays } from '#lib/features/my-work/my-work.js';
	import AvailabilitySheet from '#lib/features/planner/AvailabilitySheet.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { formatDay, formatRange } from '#lib/features/sprints/sprint-list.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import {
		datePatch,
		dayOffset,
		formatMinutes,
		packLanes,
		shiftSpan,
		withSpan,
		type DaySpan,
		type DragMode,
		loadLevel,
		memberLoad,
		SPANS,
		taskDays,
		TIME_OFF_LABEL,
		type DayLoad,
		type LoadLevel,
		type Span
	} from '#lib/features/planner/workload.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	const meId = $derived(user.me?.id ?? null);
	const canManage = $derived(user.can('workspaces.manage'));
	const days = $derived(data.range.days);
	const api = getAppProvider().api;
	type Drag = {
		id: string;
		mode: DragMode;
		origin: DaySpan;
		x: number;
		width: number;
		delta: number;
		moved: boolean;
	};
	let drag = $state<Drag | null>(null);
	let suppressClick = false;
	/** Dates already moved here while the save is on its way. */
	const overrides = new SvelteMap<string, DaySpan>();
	const preview = $derived(
		drag === null ? null : { id: drag.id, span: shiftSpan(drag.origin, drag.mode, drag.delta) }
	);
	// Saved and optimistic dates: what the bars are laid out from.
	const baseTasks = $derived(
		data.planner.tasks.map((task) => {
			const span = overrides.get(task.id);

			return span === undefined ? task : withSpan(task, span);
		})
	);
	// Plus the bar being dragged, so the day totals follow it live.
	const liveTasks = $derived(
		preview === null
			? baseTasks
			: baseTasks.map((task) => (task.id === preview.id ? withSpan(task, preview.span) : task))
	);
	const scheduled = $derived(liveTasks.filter((task) => taskDays(task) !== null));
	const unscheduled = $derived(baseTasks.filter((task) => taskDays(task) === null));
	let query = $state('');
	let expanded = $state<Record<string, boolean>>({});
	let sheetOpen = $state(false);
	let sheetForId = $state<string | null>(null);
	let pickerOpen = $state(false);
	let scroller = $state<HTMLDivElement | null>(null);
	const sheetFor = $derived(
		data.planner.members.find((member) => member.user_id === sheetForId) ?? null
	);

	const members = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		const list = data.planner.members.filter((member) =>
			member.display_name.toLowerCase().includes(needle)
		);

		// You first, like ClickUp's workload.
		return [...list].sort(
			(left, right) => Number(right.user_id === meId) - Number(left.user_id === meId)
		);
	});
	const loads = $derived(
		new Map(
			data.planner.members.map((member) => [
				member.user_id,
				memberLoad(member, scheduled, data.planner.time_off, days)
			])
		)
	);
	const totals = $derived.by(() => {
		let capacity = 0;
		let planned = 0;

		for (const rows of loads.values()) {
			for (const load of rows) {
				capacity += load.capacity;
				planned += load.planned;
			}
		}

		return { capacity, planned };
	});
	const overloaded = $derived(
		[...loads.values()].filter((rows) => rows.some((load) => loadLevel(load) === 'over')).length
	);
	const awayToday = $derived(
		data.planner.time_off.filter(
			(item) => item.start_date <= data.today && item.end_date >= data.today
		).length
	);
	const title = $derived(
		`${new Date(`${data.range.from}T00:00:00Z`).toLocaleDateString(undefined, { month: 'short', day: 'numeric', timeZone: 'UTC' })} – ${new Date(`${data.range.to}T00:00:00Z`).toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' })}`
	);
	const spanDays = $derived(SPANS.find((span) => span.id === data.span)?.days ?? 14);

	function go(start: string, span: Span = data.span): void {
		void goto(`${resolve('/(protected)/planner')}?start=${start}&span=${span}`, {
			state: {},
			replace: true
		});
	}

	function pickDate(next: DateValue | undefined): void {
		if (next === undefined) return;
		pickerOpen = false;
		go(next.toString());
	}

	/** ← / → page through the weeks and T jumps back to today, unless you're typing. */
	function onKeydown(event: KeyboardEvent): void {
		if (drag !== null) {
			if (event.key === 'Escape') {
				suppressClick = drag.moved;
				drag = null;
				event.preventDefault();
			}

			return;
		}
		if (event.metaKey || event.ctrlKey || event.altKey || sheetOpen || pickerOpen) return;
		const target = event.target;

		if (
			target instanceof Element &&
			target.closest('input, textarea, select, [contenteditable="true"]')
		)
			return;
		const step = event.shiftKey ? 7 : spanDays;

		if (event.key === 'ArrowLeft') go(addDays(data.range.from, -step));
		else if (event.key === 'ArrowRight') go(addDays(data.range.from, step));
		else if (event.key === 't' || event.key === 'T') go(data.today);
		else return;
		event.preventDefault();
	}

	// Bring today's column into view (just right of the pinned names) when the range has it.
	$effect(() => {
		if (scroller === null || data.range.from === '') return;
		const cell = scroller.querySelector<HTMLElement>('[data-today]');

		scroller.scrollLeft = cell === null ? 0 : Math.max(0, cell.offsetLeft - 240 - 64);
	});

	function openSheet(member: PlannerMemberResponse): void {
		sheetForId = member.user_id;
		sheetOpen = true;
	}

	const mayEdit = (member: PlannerMemberResponse) => member.user_id === meId || canManage;
	const me = $derived(data.planner.members.find((member) => member.user_id === meId) ?? null);
	const dayLabel = (day: string) =>
		new Date(`${day}T00:00:00Z`).toLocaleDateString(undefined, {
			weekday: 'short',
			timeZone: 'UTC'
		});
	const dayNumber = (day: string) => Number(day.slice(8, 10));
	const weekTotal = (rows: readonly DayLoad[]) => ({
		capacity: rows.reduce((sum, load) => sum + load.capacity, 0),
		planned: rows.reduce((sum, load) => sum + load.planned, 0)
	});
	const LEVEL: Record<LoadLevel, string> = {
		none: 'bg-transparent',
		under: 'bg-ok/70',
		near: 'bg-warn/80',
		over: 'bg-bad/80',
		off: 'bg-transparent'
	};
	/** Where a span sits in the grid, clamped to the shown days; `cut*` when it runs past them. */
	function columnsOf(span: DaySpan): {
		start: number;
		end: number;
		cutStart: boolean;
		cutEnd: boolean;
		visible: boolean;
	} {
		const from = days[0] ?? data.range.from;
		const last = days.length - 1;
		const first = dayOffset(from, span.start);
		const final = dayOffset(from, span.end);

		return {
			start: Math.min(Math.max(first, 0), last) + 2,
			end: Math.min(Math.max(final, 0), last) + 3,
			cutStart: first < 0,
			cutEnd: final > last,
			visible: final >= 0 && first <= last
		};
	}
	/** One person's bars, packed into lanes from their pre-drag dates so they don't jump. */
	function barsOf(member: PlannerMemberResponse) {
		const placed = baseTasks.flatMap((task) => {
			const span = taskDays(task);

			if (span === null || !task.assignee_ids.includes(member.user_id)) return [];
			const columns = columnsOf(span);

			return columns.visible ? [{ task, span, columns }] : [];
		});
		const { lanes, count } = packLanes(
			placed.map(({ task, columns }) => ({ id: task.id, start: columns.start, end: columns.end }))
		);

		return {
			count,
			bars: placed.map(({ task, span, columns }) => {
				const shown = preview !== null && preview.id === task.id ? preview.span : span;

				return {
					task,
					span: shown,
					lane: lanes.get(task.id) ?? 0,
					columns: shown === span ? columns : columnsOf(shown)
				};
			})
		};
	}
	const spanLabel = (span: DaySpan) =>
		span.start === span.end ? formatDay(span.start) : formatRange(span.start, span.end);

	function onBarDown(event: PointerEvent, task: PlannerTaskResponse): void {
		const bar = event.currentTarget;

		if (event.button !== 0 || !(bar instanceof HTMLElement)) return;
		const origin = taskDays(task);
		const grid = bar.closest<HTMLElement>('[data-bars]');

		if (origin === null || grid === null) return;
		const edge =
			event.target instanceof Element
				? event.target.closest<HTMLElement>('[data-edge]')?.dataset.edge
				: undefined;

		bar.setPointerCapture(event.pointerId);
		drag = {
			id: task.id,
			mode: edge === 'start' || edge === 'end' ? edge : 'move',
			origin,
			x: event.clientX,
			width: Math.max(1, (grid.clientWidth - 240) / days.length),
			delta: 0,
			moved: false
		};
	}

	function onBarMove(event: PointerEvent): void {
		if (drag === null) return;
		const dx = event.clientX - drag.x;

		if (Math.abs(dx) > 3) drag.moved = true;
		const delta = Math.round(dx / drag.width);

		if (delta !== drag.delta) drag.delta = delta;
	}

	function onBarUp(): void {
		if (drag === null) return;
		const done = drag;

		drag = null;
		if (done.moved) suppressClick = true;
		if (done.delta === 0) return;
		const task = data.planner.tasks.find((item) => item.id === done.id);

		if (task !== undefined)
			void reschedule(task, done.origin, shiftSpan(done.origin, done.mode, done.delta), true);
	}

	function onBarClick(event: MouseEvent): void {
		if (!suppressClick) return;
		suppressClick = false;
		event.preventDefault();
	}

	async function reschedule(
		task: PlannerTaskResponse,
		from: DaySpan,
		to: DaySpan,
		undoable: boolean
	): Promise<void> {
		overrides.set(task.id, to);
		try {
			await api.tasks.update(task.id, datePatch(task, to));
			await invalidate('planner');
			if (undoable)
				toast.success(`${task.key} moved to ${spanLabel(to)}`, {
					action: { label: 'Undo', onClick: () => void reschedule(task, to, from, false) }
				});
		} catch (error: unknown) {
			toast.error(describeApiError(error, `Could not reschedule ${task.key}.`));
		} finally {
			overrides.delete(task.id);
		}
	}
	const taskHref = (task: PlannerTaskResponse) =>
		resolve('/(protected)/tasks/[taskId]', { taskId: task.id });
	const gridStyle = $derived(
		`grid-template-columns: 240px repeat(${days.length}, minmax(64px, 1fr));`
	);
</script>

<svelte:head><title>Planner · Lava Up</title></svelte:head>
<svelte:window onkeydown={onKeydown} />

<div class="mx-auto grid w-full max-w-[1500px] gap-5 px-6 py-6">
	<header class="flex flex-wrap items-end justify-between gap-4">
		<div class="grid gap-1">
			<h1 class="text-[22px] font-semibold tracking-tight text-ink">Planner</h1>
			<p class="text-[13px] text-ink2">
				Who has room, who is overloaded and who is away. Estimates spread over each task's dates.
			</p>
		</div>
		<div class="flex items-center gap-2">
			{#if me !== null}
				<Button variant="outline" onclick={() => openSheet(me)}>
					<Settings2Icon /> My availability
				</Button>
			{/if}
		</div>
	</header>

	<div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
		<Card.Root class="gap-1 bg-panel px-4 ring-line">
			<span class="text-[12px] text-ink3">Team capacity</span>
			<span class="text-[20px] font-semibold text-ink tnum">{formatMinutes(totals.capacity)}</span>
		</Card.Root>
		<Card.Root class="gap-1 bg-panel px-4 ring-line">
			<span class="text-[12px] text-ink3">Planned</span>
			<span class="text-[20px] font-semibold text-ink tnum">
				{formatMinutes(totals.planned)}
				<span class="text-[13px] font-normal text-ink3">
					· {totals.capacity === 0 ? 0 : Math.round((totals.planned / totals.capacity) * 100)}%
				</span>
			</span>
		</Card.Root>
		<Card.Root class="gap-1 bg-panel px-4 ring-line">
			<span class="text-[12px] text-ink3">Overloaded people</span>
			<span class={cn('text-[20px] font-semibold tnum', overloaded > 0 ? 'text-bad' : 'text-ink')}>
				{overloaded}
			</span>
		</Card.Root>
		<Card.Root class="gap-1 bg-panel px-4 ring-line">
			<span class="text-[12px] text-ink3">Away today</span>
			<span class="text-[20px] font-semibold text-ink tnum">{awayToday}</span>
		</Card.Root>
	</div>

	<Card.Root class="gap-0 overflow-hidden bg-panel py-0 ring-line">
		<div class="flex flex-wrap items-center gap-3 border-b border-line px-4 py-3">
			<div class="flex items-center gap-1">
				<Button
					variant="ghost"
					size="icon-sm"
					aria-label="Previous"
					title="Previous (←, Shift+← for one week)"
					onclick={() => go(addDays(data.range.from, -spanDays))}
				>
					<ChevronLeftIcon />
				</Button>
				<Button
					variant="outline"
					size="sm"
					title="Jump to today (T)"
					onclick={() => go(data.today)}
				>
					Today
				</Button>
				<Button
					variant="ghost"
					size="icon-sm"
					aria-label="Next"
					title="Next (→, Shift+→ for one week)"
					onclick={() => go(addDays(data.range.from, spanDays))}
				>
					<ChevronRightIcon />
				</Button>
			</div>
			<h2>
				<Popover.Root bind:open={pickerOpen}>
					<Popover.Trigger
						class="-ml-1 flex items-center gap-1.5 rounded-md px-2 py-1 text-[14px] font-semibold text-ink tnum outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-lava/50"
						aria-label="Pick a date to jump to"
					>
						<CalendarIcon class="size-4 text-ink3" />
						{title}
						<ChevronDownIcon class="size-3.5 text-ink3" />
					</Popover.Trigger>
					<Popover.Content align="start" class="w-auto p-2">
						<Calendar value={parseDate(data.range.from)} onValueChange={pickDate} class="p-0" />
						<p class="px-1 pt-1.5 text-[11.5px] text-ink3">Shows the week that day falls in.</p>
					</Popover.Content>
				</Popover.Root>
			</h2>
			<Tabs.Root
				value={data.span}
				onValueChange={(value: string) => {
					const span = SPANS.find((item) => item.id === value);

					if (span !== undefined) go(data.range.from, span.id);
				}}
				class="ml-auto"
			>
				<Tabs.List>
					{#each SPANS as span (span.id)}
						<Tabs.Trigger value={span.id}>{span.label}</Tabs.Trigger>
					{/each}
				</Tabs.List>
			</Tabs.Root>
			<InputGroup.Root class="w-56">
				<InputGroup.Addon><SearchIcon /></InputGroup.Addon>
				<InputGroup.Input placeholder="Find a person" bind:value={query} />
			</InputGroup.Root>
		</div>

		<div class="overflow-x-auto" bind:this={scroller}>
			<div class="min-w-fit" role="table" aria-label="Workload per person and day">
				<div
					class="sticky top-0 z-10 grid border-b border-line bg-panel text-[11.5px]"
					style={gridStyle}
					role="row"
				>
					<div
						class="sticky left-0 z-[1] bg-panel px-4 py-2.5 font-medium text-ink3"
						role="columnheader"
					>
						Person
					</div>
					{#each days as day (day)}
						<div
							role="columnheader"
							data-today={day === data.today ? '' : undefined}
							class={cn(
								'flex flex-col items-center justify-center border-l border-line/60 py-1.5',
								day === data.today && 'bg-lava/10'
							)}
						>
							<span class="text-ink3 uppercase">{dayLabel(day)}</span>
							<span
								class={cn(
									'mt-0.5 flex size-6 items-center justify-center rounded-full text-[12.5px] font-medium tnum',
									day === data.today ? 'bg-lava text-white' : 'text-ink'
								)}
							>
								{dayNumber(day)}
							</span>
						</div>
					{/each}
				</div>

				{#each members as member (member.user_id)}
					{@const rows = loads.get(member.user_id) ?? []}
					{@const total = weekTotal(rows)}
					{@const open = expanded[member.user_id] ?? false}
					<div class="border-b border-line/70" role="rowgroup">
						<div class="grid min-h-14 items-stretch" style={gridStyle} role="row">
							<div
								class="sticky left-0 z-[1] flex items-center gap-2 bg-panel px-3"
								role="rowheader"
							>
								<Button
									variant="ghost"
									size="icon-xs"
									aria-label={open ? 'Hide tasks' : 'Show tasks'}
									aria-expanded={open}
									class="text-ink3"
									onclick={() => (expanded = { ...expanded, [member.user_id]: !open })}
								>
									<ChevronDownIcon class={cn('transition-transform', !open && '-rotate-90')} />
								</Button>
								<UserAvatar userId={member.user_id} name={member.display_name} size="sm" />
								<div class="grid min-w-0 flex-1">
									<span class="truncate text-[13px] font-medium text-ink">
										{member.display_name}
										{#if member.user_id === meId}<span class="text-ink3">(you)</span>{/if}
									</span>
									<span
										class={cn(
											'text-[11.5px] tnum',
											total.planned > total.capacity ? 'text-bad' : 'text-ink3'
										)}
									>
										{formatMinutes(total.planned)} / {formatMinutes(total.capacity)}
									</span>
								</div>
								{#if mayEdit(member)}
									<Button
										variant="ghost"
										size="icon-xs"
										class="text-ink3 hover:text-ink"
										aria-label={`Availability of ${member.display_name}`}
										onclick={() => openSheet(member)}
									>
										<CalendarClockIcon />
									</Button>
								{/if}
							</div>
							{#each rows as load (load.day)}
								{@const level = loadLevel(load)}
								<Tooltip.Root>
									<Tooltip.Trigger
										class={cn(
											'relative flex flex-col items-stretch justify-end gap-1 border-l border-line/60 px-1.5 pb-1.5 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring',
											load.day === data.today && 'bg-lava/5',
											!load.working &&
												load.off === null &&
												'bg-[repeating-linear-gradient(135deg,transparent_0_6px,var(--color-line)_6px_7px)] opacity-60',
											load.off !== null && 'bg-sky-500/10'
										)}
										role="cell"
									>
										{#if load.off !== null}
											<span
												class="mt-auto flex items-center justify-center gap-1 rounded bg-sky-500/20 py-1 text-[10.5px] font-medium text-sky-300"
											>
												<PalmtreeIcon class="size-3" />{TIME_OFF_LABEL[load.off.kind]}
											</span>
										{:else if load.planned > 0 || load.capacity > 0}
											<span
												class={cn(
													'text-center text-[11px] tnum',
													level === 'over' ? 'font-semibold text-bad' : 'text-ink2'
												)}
											>
												{load.planned > 0 ? formatMinutes(load.planned) : ''}
											</span>
											<span class="h-1.5 overflow-hidden rounded-full bg-line/70">
												<span
													class={cn('block h-full rounded-full', LEVEL[level])}
													style={`width: ${load.capacity === 0 ? 100 : Math.min(100, (load.planned / load.capacity) * 100)}%`}
												></span>
											</span>
										{/if}
									</Tooltip.Trigger>
									<Tooltip.Content>
										{#if load.off !== null}
											{TIME_OFF_LABEL[load.off.kind]}{load.off.note === null
												? ''
												: ` · ${load.off.note}`}
										{:else}
											{formatMinutes(load.planned)} planned of {formatMinutes(load.capacity)}
											· {load.tasks.length}
											{load.tasks.length === 1 ? 'task' : 'tasks'}
										{/if}
									</Tooltip.Content>
								</Tooltip.Root>
							{/each}
						</div>
						{#if open}
							{@const timeline = barsOf(member)}
							{@const lanes = Math.max(1, timeline.count)}
							<div
								class="grid border-t border-line/50 bg-card2/20"
								style={`${gridStyle} grid-template-rows: 6px repeat(${lanes}, 30px) 6px;`}
								data-bars
							>
								<div
									class="sticky left-0 z-[3] flex flex-col gap-0.5 bg-panel py-2 pr-3 pl-[52px]"
									style="grid-column: 1; grid-row: 1 / -1"
								>
									<span class="text-[12px] font-medium text-ink2 tnum">
										{timeline.bars.length}
										{timeline.bars.length === 1 ? 'task' : 'tasks'} in view
									</span>
									{#if timeline.bars.length > 0}
										<span class="text-[11px] text-ink3">Drag to move · edges to resize</span>
									{/if}
								</div>
								{#each rows as load, index (load.day)}
									<div
										class={cn(
											'border-l border-line/50',
											load.day === data.today && 'bg-lava/5',
											!load.working &&
												load.off === null &&
												'bg-[repeating-linear-gradient(135deg,transparent_0_6px,var(--color-line)_6px_7px)] opacity-60',
											load.off !== null && 'bg-sky-500/5'
										)}
										style={`grid-column: ${index + 2}; grid-row: 1 / -1`}
										aria-hidden="true"
									></div>
								{/each}
								{#each timeline.bars as bar (bar.task.id)}
									{@const dragging = drag !== null && drag.id === bar.task.id}
									<a
										href={taskHref(bar.task)}
										draggable="false"
										class={cn(
											'group/bar relative z-[1] mx-[3px] my-[3px] flex min-w-0 touch-none items-center gap-1.5 overflow-hidden rounded-md px-2.5 text-[12px] text-ink transition-[filter,box-shadow] select-none hover:brightness-125',
											dragging ? 'z-[2] cursor-grabbing shadow-lg ring-2 ring-lava' : 'cursor-grab',
											bar.columns.cutStart && 'rounded-l-none',
											bar.columns.cutEnd && 'rounded-r-none'
										)}
										style={`grid-column: ${bar.columns.start} / ${bar.columns.end}; grid-row: ${bar.lane + 2}; background: color-mix(in oklab, ${bar.task.status_color} 22%, var(--color-panel)); box-shadow: inset ${bar.columns.cutStart ? 0 : 3}px 0 0 ${bar.task.status_color};`}
										title={`${bar.task.key} ${bar.task.title} · ${bar.task.status_name} · ${spanLabel(bar.span)}`}
										onpointerdown={(event) => onBarDown(event, bar.task)}
										onpointermove={onBarMove}
										onpointerup={onBarUp}
										onpointercancel={() => (drag = null)}
										onclick={onBarClick}
									>
										{#if bar.columns.cutStart}
											<ChevronsLeftIcon class="-ml-1 size-3.5 shrink-0 text-ink3" />
										{:else}
											<span
												data-edge="start"
												class="absolute inset-y-0 left-0 flex w-2 cursor-ew-resize items-center justify-center opacity-0 group-hover/bar:opacity-100"
											>
												<span class="h-3 w-0.5 rounded-full bg-ink/60"></span>
											</span>
										{/if}
										<span class="shrink-0 text-[11px] text-ink3 tnum">{bar.task.key}</span>
										<span class="truncate font-medium">{bar.task.title}</span>
										{#if dragging}
											<span class="ml-auto shrink-0 text-[11px] font-medium text-lava tnum">
												{spanLabel(bar.span)}
											</span>
										{:else if bar.task.time_estimate_minutes !== null}
											<span class="ml-auto shrink-0 text-[11px] text-ink3 tnum">
												{formatMinutes(bar.task.time_estimate_minutes)}
											</span>
										{/if}
										{#if bar.columns.cutEnd}
											<ChevronsRightIcon class="-mr-1 size-3.5 shrink-0 text-ink3" />
										{:else}
											<span
												data-edge="end"
												class="absolute inset-y-0 right-0 flex w-2 cursor-ew-resize items-center justify-center opacity-0 group-hover/bar:opacity-100"
											>
												<span class="h-3 w-0.5 rounded-full bg-ink/60"></span>
											</span>
										{/if}
									</a>
								{:else}
									<p
										class="z-[1] self-center px-3 text-[12px] text-ink3"
										style="grid-column: 2 / -1; grid-row: 2"
									>
										Nothing scheduled in these weeks.
									</p>
								{/each}
							</div>
						{/if}
					</div>
				{:else}
					<p class="px-4 py-10 text-center text-[13px] text-ink3">Nobody matches.</p>
				{/each}
			</div>
		</div>
		<div
			class="flex flex-wrap items-center gap-4 border-t border-line px-4 py-2.5 text-[11.5px] text-ink3"
		>
			<span class="flex items-center gap-1.5">
				<span class="size-2 rounded-full bg-ok/70"></span>Has room
			</span>
			<span class="flex items-center gap-1.5">
				<span class="size-2 rounded-full bg-warn/80"></span>Nearly full
			</span>
			<span class="flex items-center gap-1.5">
				<span class="size-2 rounded-full bg-bad/80"></span>Overloaded
			</span>
			<span class="flex items-center gap-1.5">
				<span class="size-2 rounded-full bg-sky-400/60"></span>Time off
			</span>
			<span class="ml-auto">
				Only tasks with an assignee, dates and a time estimate count toward the load.
			</span>
		</div>
	</Card.Root>

	{#if unscheduled.length > 0}
		<Card.Root class="gap-0 bg-panel py-0 ring-line">
			<Card.Header class="border-b border-line py-3">
				<Card.Title class="text-[14px]">Unscheduled</Card.Title>
				<Card.Description>
					Open assigned work with no dates. Give it dates to plan it.
				</Card.Description>
				<Card.Action><Badge variant="secondary">{unscheduled.length}</Badge></Card.Action>
			</Card.Header>
			<ul class="divide-y divide-line/70">
				{#each unscheduled.slice(0, 30) as task (task.id)}
					<li>
						<a
							href={taskHref(task)}
							class="flex items-center gap-3 px-4 py-2.5 text-[13px] hover:bg-hover"
						>
							<span class="size-2 shrink-0 rounded-full" style={`background: ${task.status_color}`}
							></span>
							<span class="shrink-0 text-ink3 tnum">{task.key}</span>
							<span class="min-w-0 flex-1 truncate text-ink">{task.title}</span>
							<span class="hidden text-[12px] text-ink3 md:inline">
								{task.space_name} / {task.list_name}
							</span>
							<span class="flex -space-x-1.5">
								{#each task.assignee_ids.slice(0, 3) as userId (userId)}
									{@const person = data.planner.members.find((member) => member.user_id === userId)}
									<UserAvatar {userId} name={person?.display_name ?? 'Someone'} />
								{/each}
							</span>
						</a>
					</li>
				{/each}
			</ul>
		</Card.Root>
	{/if}
</div>

<AvailabilitySheet
	bind:open={sheetOpen}
	member={sheetFor}
	timeOff={data.planner.time_off}
	isSelf={sheetFor?.user_id === meId}
	today={data.today}
/>
