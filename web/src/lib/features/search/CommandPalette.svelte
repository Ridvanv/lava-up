<script lang="ts">
	import CornerDownLeftIcon from '@lucide/svelte/icons/corner-down-left';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import SquareCheckIcon from '@lucide/svelte/icons/square-check';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { onDestroy } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import * as Command from '#lib/components/ui/command/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { allLists } from '#lib/components/layout/sidebar-filter.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { SPRINT_VIEWS, viewFromRouteId, viewHref } from '#lib/features/sprints/views.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { matchesQuery, PALETTE_ACTIONS, type PaletteAction } from './palette-actions';
	import { MIN_QUERY_LENGTH, SearchState, type SearchResult } from './search-state.svelte';

	let { spaces }: { spaces: readonly SpaceNode[] } = $props();

	const shell = getShellState();
	const search = new SearchState(getAppProvider());
	let query = $state('');
	let timer: ReturnType<typeof setTimeout> | undefined;

	const onSprintPage = $derived(viewFromRouteId(page.route.id) !== null);
	const actions = $derived(PALETTE_ACTIONS.filter((action) => matchesQuery(action.label, query)));
	const sprints = $derived(
		query.trim().length < MIN_QUERY_LENGTH
			? []
			: allLists(spaces)
					.flatMap((list) => list.sprints.map((sprint) => ({ ...sprint, listName: list.name })))
					.filter((sprint) => matchesQuery(`${sprint.name} ${sprint.listName}`, query))
					.slice(0, 6)
	);
	const tasks = $derived(search.results.filter((hit) => hit.kind === 'task'));

	// Debounced in the component, not the state class.
	$effect(() => {
		const value = query;

		clearTimeout(timer);
		timer = setTimeout(() => void search.run(value, spaces), 250);
	});
	$effect(() => {
		if (!shell.paletteOpen) query = '';
	});
	onDestroy(() => {
		clearTimeout(timer);
		search.dispose();
	});

	const enabled = (action: PaletteAction) =>
		action.available === 'always' ||
		(onSprintPage && (action.id !== 'create-task' || shell.createTask !== null));

	function close(): void {
		shell.paletteOpen = false;
	}

	// Runs after the dialog has closed, so the dialog's focus restore can't steal the new input's focus.
	let afterClose: (() => void) | null = null;

	function runAction(action: PaletteAction): void {
		if (action.id === 'create-task') afterClose = shell.createTask;
		close();
		if (action.id === 'my-work') void goto(resolve('/(protected)/dashboard'));
		if (action.id === 'inbox') void goto(resolve('/(protected)/notifications'));
		if (action.id === 'planner') void goto(resolve('/(protected)/planner'));
		if (action.id === 'chat') void goto(resolve('/(protected)/chat'));
		if (action.id === 'dashboards') void goto(resolve('/(protected)/dashboards'));
		if (action.id === 'workspace-settings') void goto(resolve('/(protected)/settings'));
		if (action.id === 'create-space') {
			shell.sidebarOpen = true;
			shell.creatingSpace = true;
		}
		const sprintId = page.params['sprintId'];
		const viewId = action.id.startsWith('view-') ? action.id.slice(5) : null;
		const target = SPRINT_VIEWS.find((view) => view.id === viewId);

		if (target !== undefined && sprintId !== undefined) {
			void goto(viewHref(resolve('/(protected)/sprints/[sprintId]', { sprintId }), target));
		}
	}

	async function openTask(hit: SearchResult): Promise<void> {
		close();
		try {
			const task = await search.task(hit.id);

			if (task.sprint_id === null) {
				toast.info(
					`${task.key} is not in a sprint yet. The task page arrives with the task sheet.`
				);

				return;
			}
			const href = resolve('/(protected)/sprints/[sprintId]', { sprintId: task.sprint_id });

			await goto(`${href}?task=${encodeURIComponent(task.key)}`);
		} catch {
			toast.error('Could not open that task.');
		}
	}

	const item =
		'h-10 gap-3 rounded-lg! px-3 text-[14px] text-ink data-selected:bg-hover [&_svg]:text-ink2';
	const heading =
		'**:data-command-group-heading:px-3 **:data-command-group-heading:pt-3 **:data-command-group-heading:text-[11px] **:data-command-group-heading:font-semibold **:data-command-group-heading:tracking-[0.06em] **:data-command-group-heading:text-ink2 **:data-command-group-heading:uppercase';
</script>

<Command.Dialog
	bind:open={shell.paletteOpen}
	shouldFilter={false}
	onCloseAutoFocus={(event: Event) => {
		if (afterClose === null) return;
		event.preventDefault();
		afterClose();
		afterClose = null;
	}}
	title="Search and commands"
	description="Search tasks and sprints, or run a command"
	class="top-[12vh] border border-line bg-popover sm:max-w-[600px]"
>
	<div class="flex items-center border-b border-line px-4">
		<CommandPrimitive.Input
			bind:value={query}
			placeholder="Search tasks, lists or type a command…"
			class="h-14 w-full bg-transparent text-[15px] text-ink outline-none placeholder:text-ink3"
		/>
		{#if search.isLoading}<Spinner class="size-4 text-ink3" />{/if}
	</div>
	<Command.List class="max-h-[min(60vh,520px)] p-2">
		{#if actions.length > 0}
			<Command.Group heading="Actions" class={heading}>
				{#each actions as action (action.id)}
					<Command.Item
						value={action.id}
						disabled={!enabled(action)}
						class={item}
						onSelect={() => runAction(action)}
					>
						<action.icon class="size-4" />
						{action.label}
						<Command.Shortcut class="text-[11px] tracking-normal text-ink3">
							{#if !enabled(action)}
								Open a sprint
							{:else}
								<CornerDownLeftIcon
									class="hidden size-3.5 group-data-selected/command-item:block"
								/>
							{/if}
						</Command.Shortcut>
					</Command.Item>
				{/each}
			</Command.Group>
		{/if}
		{#if sprints.length > 0}
			<Command.Group heading="Sprints" class={heading}>
				{#each sprints as sprint (sprint.id)}
					<Command.Item
						value={`sprint-${sprint.id}`}
						class={item}
						onSelect={() => {
							close();
							void goto(resolve('/(protected)/sprints/[sprintId]', { sprintId: sprint.id }));
						}}
					>
						<ListTodoIcon class="size-4" />
						<span class="truncate">{sprint.name}</span>
						<Command.Shortcut class="max-w-40 truncate text-[12px] tracking-normal text-ink3">
							{sprint.listName}
						</Command.Shortcut>
					</Command.Item>
				{/each}
			</Command.Group>
		{/if}
		{#if tasks.length > 0}
			<Command.Group heading="Tasks" class={heading}>
				{#each tasks as hit (hit.id)}
					<Command.Item value={`task-${hit.id}`} class={item} onSelect={() => void openTask(hit)}>
						<SquareCheckIcon class="size-4" />
						<span class="shrink-0 font-mono text-[12px] text-ink3">{hit.key}</span>
						<span class="truncate">{hit.title}</span>
						<Command.Shortcut class="shrink-0 text-[12px] tracking-normal text-ink3">
							{hit.spaceName}
						</Command.Shortcut>
					</Command.Item>
				{/each}
			</Command.Group>
		{/if}
		{#if actions.length === 0 && sprints.length === 0 && tasks.length === 0 && !search.isLoading}
			<p class="px-3 py-6 text-center text-[13px] text-ink3">
				{search.failed ? 'Search failed. Check your connection and try again.' : 'No results.'}
			</p>
		{/if}
	</Command.List>
</Command.Dialog>
