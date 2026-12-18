<script lang="ts">
	import { SkeletonRows } from '#lib/components/custom/skeleton-rows/index.js';
	import SearchIcon from '@lucide/svelte/icons/search';
	import XIcon from '@lucide/svelte/icons/x';
	import { untrack } from 'svelte';
	import type { StatusResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { BacklogState } from '#lib/features/sprints/backlog/backlog-state.svelte.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { todayIso } from '#lib/features/sprints/sprint-list.js';
	import AssigneeCell from '#lib/features/tasks/components/cells/AssigneeCell.svelte';
	import DueDateCell from '#lib/features/tasks/components/cells/DueDateCell.svelte';
	import PointsCell from '#lib/features/tasks/components/cells/PointsCell.svelte';
	import PriorityCell from '#lib/features/tasks/components/cells/PriorityCell.svelte';
	import StatusCell from '#lib/features/tasks/components/cells/StatusCell.svelte';
	import { setTaskActions, TaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { chipClass } from './chip';

	// "Which tickets": every ticket of the sprint, or only the picked ones (a Review message per ticket,
	// each tagging its own reviewer). The tickets show as the List view's rows, with the same editable
	// cells (status, assignees, due date, priority, points) and optimistic edits.
	type Props = {
		listId: string;
		sprintId: string;
		statuses: readonly StatusResponse[];
		selected: readonly string[];
		/** Keys of tickets picked earlier that may no longer be in this sprint. */
		known: ReadonlyMap<string, string>;
		/** The picked ticket ids, with their keys ("WEB-12") for the rule's name and summary. */
		onChange: (ids: string[], keys: ReadonlyMap<string, string>) => void;
	};
	let { listId, sprintId, statuses, selected, known, onChange }: Props = $props();

	const app = getAppProvider();
	const store = new BacklogState(app, []);
	const actions = new TaskActions(
		app,
		store,
		untrack(() => sprintId)
	);
	const today = todayIso();
	const COLUMNS =
		'grid grid-cols-[28px_minmax(12rem,1fr)_8rem_6.5rem_6.5rem_6.5rem_4.5rem] items-center gap-x-2';
	let loading = $state(false);
	let failed = $state<string | null>(null);
	let picking = $state(false);
	let query = $state('');
	setTaskActions(actions);

	const onlySome = $derived(picking || selected.length > 0);
	const shown = $derived(
		store.tasks.filter((task) =>
			`${task.key} ${task.title}`.toLowerCase().includes(query.trim().toLowerCase())
		)
	);
	const keyOf = (id: string) =>
		store.tasks.find((task) => task.id === id)?.key ?? known.get(id) ?? 'Ticket';

	// Props are live getters on the builder's draft, which changes with every tick: read them through
	// deriveds so the tickets load again only when the list or sprint really changes.
	const scopeList = $derived(listId);
	const scopeSprint = $derived(sprintId);

	$effect(() => {
		const scope = { listId: scopeList, sprintId: scopeSprint };

		untrack(() => {
			actions.scopeSprintId = scope.sprintId;
			loading = true;
			failed = null;
		});
		app.api.tasks
			.listGroupsTasks(scope.listId, { sprint_id: scope.sprintId, top_level: true, limit: 100 })
			.then(
				(page) => {
					if (scope.sprintId === untrack(() => scopeSprint)) store.hydrate(page.items);
				},
				(problem: unknown) => {
					failed = describeApiError(problem, 'Could not load the sprint’s tickets.');
				}
			)
			.finally(() => (loading = false));
	});

	function toggle(id: string, on: boolean): void {
		const ids = on ? [...selected, id] : selected.filter((item) => item !== id);

		onChange(ids, new Map(ids.map((item) => [item, keyOf(item)])));
	}
</script>

<div class="grid gap-2">
	<div class="flex flex-wrap gap-1.5" role="group" aria-label="Tickets">
		<Button
			variant="ghost"
			aria-pressed={!onlySome}
			class={chipClass(!onlySome)}
			onclick={() => {
				picking = false;
				onChange([], new Map());
			}}
		>
			Every ticket in the sprint
		</Button>
		<Button
			variant="ghost"
			aria-pressed={onlySome}
			class={chipClass(onlySome)}
			onclick={() => (picking = true)}
		>
			Only some tickets{selected.length > 0 ? ` · ${String(selected.length)}` : ''}
		</Button>
	</div>
	{#if onlySome}
		{#if selected.length > 0}
			<div class="flex flex-wrap gap-1.5">
				{#each selected as id (id)}
					<span
						class="flex h-6 items-center gap-1 rounded-md bg-hover pr-0.5 pl-2 font-mono text-[11.5px] text-ink"
					>
						{keyOf(id)}
						<Button
							variant="ghost"
							size="icon-xs"
							class="size-5 text-ink3"
							aria-label={`Remove ${keyOf(id)}`}
							onclick={() => toggle(id, false)}
						>
							<XIcon />
						</Button>
					</span>
				{/each}
			</div>
		{/if}
		<div class="overflow-hidden rounded-lg border border-line">
			<label class="flex h-8 items-center gap-2 border-b border-line2 bg-app px-2.5 text-ink3">
				<SearchIcon class="size-3.5" />
				<span class="sr-only">Search tickets</span>
				<input
					bind:value={query}
					placeholder="Search tickets in this sprint"
					class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
				/>
			</label>
			<div class="max-h-80 overflow-auto" role="table" aria-label="Tickets in the sprint">
				<div class="min-w-[44rem]">
					<div
						role="row"
						class={cn(
							COLUMNS,
							'sticky top-0 z-10 h-8 border-b border-line2 bg-panel px-2 text-[12px] text-ink3'
						)}
					>
						<span role="columnheader"><span class="sr-only">Pick</span></span>
						<span role="columnheader">Name</span>
						<span role="columnheader" class="px-2.5">Status</span>
						<span role="columnheader" class="px-2.5">Assignee</span>
						<span role="columnheader" class="px-2.5">Due date</span>
						<span role="columnheader" class="px-2.5">Priority</span>
						<span role="columnheader" class="px-2.5">Points</span>
					</div>
					{#if loading && store.tasks.length === 0}
						<SkeletonRows rows={4} cells={[96, 64, 64, 64, 32]} />
					{:else if failed !== null}
						<p class="px-3 py-4 text-center text-[12.5px] text-bad">{failed}</p>
					{:else}
						{#each shown as task (task.id)}
							{@const on = selected.includes(task.id)}
							<div
								role="row"
								data-selected={on}
								class={cn(
									COLUMNS,
									'h-[42px] border-b border-line2 px-2 text-[13px] last:border-b-0 hover:bg-hover/40 data-[selected=true]:bg-lava/10'
								)}
							>
								<div role="cell" class="flex justify-center">
									<Checkbox
										checked={on}
										aria-label={`Pick ${task.key}`}
										onCheckedChange={(next: boolean) => toggle(task.id, next)}
									/>
								</div>
								<div role="cell" class="flex min-w-0 items-center gap-1">
									<StatusCell {task} {statuses} variant="icon" />
									<Button
										variant="ghost"
										class="h-7 min-w-0 justify-start gap-2 px-1 font-normal hover:bg-transparent"
										onclick={() => toggle(task.id, !on)}
									>
										<span class="font-mono text-[11px] text-ink3">{task.key}</span>
										<span class="truncate text-ink">{task.title}</span>
									</Button>
								</div>
								<div role="cell" class="min-w-0"><StatusCell {task} {statuses} /></div>
								<div role="cell" class="min-w-0"><AssigneeCell {task} /></div>
								<div role="cell" class="min-w-0"><DueDateCell {task} {today} /></div>
								<div role="cell" class="min-w-0"><PriorityCell {task} /></div>
								<div role="cell" class="min-w-0"><PointsCell {task} /></div>
							</div>
						{:else}
							<p class="px-3 py-4 text-center text-[12.5px] text-ink3">
								{store.tasks.length === 0
									? 'This sprint has no tickets yet.'
									: 'No ticket matches.'}
							</p>
						{/each}
					{/if}
				</div>
			</div>
		</div>
	{/if}
</div>
