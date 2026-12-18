<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import GitForkIcon from '@lucide/svelte/icons/git-fork';
	import GripVerticalIcon from '@lucide/svelte/icons/grip-vertical';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { toast } from 'svelte-sonner';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { SprintViewState } from '#lib/features/sprints/sprint-view-state.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getRowDrag } from '../row-drag.svelte';
	import { getTaskActions } from '../task-actions.svelte';
	import AddSubtaskRow from './AddSubtaskRow.svelte';
	import * as ContextMenu from '#lib/components/ui/context-menu/index.js';
	import StatusCell from './cells/StatusCell.svelte';
	import RowMenu from './RowMenu.svelte';
	import TaskMenuItems from './TaskMenuItems.svelte';
	import TaskRow from './TaskRow.svelte';
	import TaskRowCells from './TaskRowCells.svelte';
	import TaskTags from './TaskTags.svelte';
	import TagPicker from './TagPicker.svelte';

	type Props = {
		task: TaskResponse;
		view: SprintViewState;
		grid: string;
		today: string;
		zone: string;
		selected: boolean;
		selecting: boolean;
		onSelect: (selected: boolean) => void;
		highlighted?: boolean;
		statuses?: readonly StatusResponse[];
		groupPill?: { name: string; color: string } | null;
		/** 0 for a task of the view, 1+ for a subtask shown under its parent. */
		depth?: number;
	};
	let {
		task,
		view,
		grid,
		today,
		zone,
		selected,
		selecting,
		onSelect,
		highlighted = false,
		statuses,
		groupPill = null,
		depth = 0
	}: Props = $props();
	/** Width of the first (select) column: the name cell is pinned right after it. */
	const lead = $derived(grid.split(' ')[0] ?? '0px');

	const actions = getTaskActions();
	const drag = getRowDrag();
	let editing = $state(false);
	let draft = $state('');

	/** Subtasks are edited in place but not dragged or bulk-selected (they follow their parent). */
	const isSubtask = $derived(depth > 0);
	const expanded = $derived(actions.isExpanded(task.id));
	const subtasks = $derived(expanded ? (actions.subtasks[task.id] ?? []) : []);

	const dropBefore = $derived(
		drag?.isTarget({ kind: 'row', taskId: task.id, place: 'before', zone }) ?? false
	);
	const dropAfter = $derived(
		drag?.isTarget({ kind: 'row', taskId: task.id, place: 'after', zone }) ?? false
	);

	function toggleSubtasks(): void {
		actions
			.toggleSubtasks(task)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not load the subtasks.'))
			);
	}

	function startSubtask(): void {
		actions
			.startSubtask(task)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not load the subtasks.'))
			);
	}

	function startRename(): void {
		draft = task.title;
		editing = true;
	}

	function finishRename(save: boolean): void {
		if (!editing) return;

		editing = false;
		if (save)
			actions
				.rename(task, draft)
				.catch((error: unknown) =>
					toast.error(describeApiError(error, 'Could not rename the task.'))
				);
	}
</script>

<!-- Right-click opens the same menu as ⋯ (ClickUp). -->
<ContextMenu.Root>
	<ContextMenu.Trigger>
		{#snippet child({ props })}
			<div
				{...props}
				role="row"
				tabindex="-1"
				id={`task-${task.key}`}
				data-drop={isSubtask ? undefined : 'row'}
				data-task-id={task.id}
				data-zone={zone}
				data-selected={selected}
				data-highlighted={highlighted}
				data-dragging={drag?.dragId === task.id}
				class={cn(
					'group/row grid h-[42px] items-center border-t border-line2 pr-2 text-[13px] row-tint hover:bg-hover/40 data-[dragging=true]:opacity-40 data-[highlighted=true]:bg-lava/10 data-[selected=true]:bg-lava/10',
					dropBefore && 'shadow-[inset_0_2px_0_var(--color-lava2)]',
					dropAfter && 'shadow-[inset_0_-2px_0_var(--color-lava2)]'
				)}
				style={`grid-template-columns: ${grid}`}
			>
				<div role="cell" class="sticky-cell left-0 flex items-center gap-0.5 pl-0.5">
					{#if !isSubtask}
						<!-- Grip: press and move to reorder (pointer events, RowDrag). Keyboard users use the row menu. -->
						<span
							role="presentation"
							title={drag?.enabled === false
								? 'Clear the column sort to reorder'
								: `Drag ${task.key}`}
							class="relative z-10 flex h-7 w-4 cursor-grab touch-none items-center justify-center text-ink3 opacity-0 group-hover/row:opacity-100 active:cursor-grabbing"
							onpointerdown={(event) => drag?.start(event, task.id)}
						>
							<GripVerticalIcon class="size-3.5" />
						</span>
						<Checkbox
							checked={selected}
							aria-label={`Select ${task.key}`}
							class={cn(
								'transition-opacity',
								!selected &&
									!selecting &&
									'opacity-0 group-hover/row:opacity-100 focus-visible:opacity-100'
							)}
							onCheckedChange={(checked: boolean) => onSelect(checked)}
						/>
					{/if}
				</div>

				<!-- Name cell: the hover actions float over its end (no space kept for them); the tags measure what is left and give way first (TaskTags). -->
				<div
					role="cell"
					class="sticky-cell flex min-w-0 items-center gap-1.5 overflow-hidden"
					style={`left: ${lead}; padding-left: ${String(depth * 22)}px`}
				>
					<span class="flex w-5 shrink-0 justify-center">
						{#if task.subtask_count > 0}
							<Button
								variant="ghost"
								class="size-5 min-w-0 rounded p-0 text-ink3 hover:bg-hover hover:text-ink"
								aria-expanded={expanded}
								aria-label={expanded
									? `Hide subtasks of ${task.key}`
									: `Show subtasks of ${task.key}`}
								onclick={toggleSubtasks}
							>
								<ChevronRightIcon
									class={cn('size-3.5 transition-transform', expanded && 'rotate-90')}
								/>
							</Button>
						{/if}
					</span>
					<StatusCell {task} statuses={statuses ?? []} variant="icon" />

					{#if editing}
						<!-- svelte-ignore a11y_autofocus -->
						<input
							bind:value={draft}
							autofocus
							maxlength={500}
							aria-label="Task name"
							class="h-7 min-w-0 flex-1 rounded-md border border-lava bg-app px-2 text-[13px] text-ink outline-none"
							onkeydown={(event) => {
								if (event.key === 'Enter') finishRename(true);
								if (event.key === 'Escape') finishRename(false);
							}}
							onblur={() => finishRename(true)}
						/>
					{:else}
						<Button
							variant="ghost"
							class="h-auto max-w-full min-w-10 shrink justify-start p-0 font-medium text-ink hover:bg-transparent hover:underline"
							title={`${task.key} · ${task.title}`}
							aria-label={`Open ${task.key}`}
							onclick={() => void goto(resolve('/(protected)/tasks/[taskId]', { taskId: task.id }))}
						>
							<span class="truncate">{task.title}</span>
						</Button>
						{#if task.subtask_count > 0}
							<Button
								variant="ghost"
								class={cn(
									'h-5 min-w-0 shrink-0 gap-0.5 rounded px-1 text-[11.5px] font-normal text-ink3 tnum hover:bg-hover hover:text-ink',
									expanded && 'bg-hover text-ink2'
								)}
								title={expanded ? 'Hide subtasks' : 'Show subtasks'}
								aria-label={`${String(task.subtask_count)} subtasks of ${task.key}`}
								onclick={toggleSubtasks}
							>
								<GitForkIcon class="size-3" />{task.subtask_count}
							</Button>
						{/if}
						<TaskTags tags={task.tags} />
						<span
							class="absolute inset-y-0 right-0 flex items-center gap-0.5 pr-1 pl-5 opacity-0 row-fade-end group-hover/row:opacity-100 has-[:focus-visible]:opacity-100 has-[[data-state=open]]:opacity-100"
						>
							<Button
								variant="ghost"
								class="flex size-6 items-center justify-center rounded-md font-normal text-ink3 hover:bg-hover hover:text-ink"
								aria-label={`Add a subtask to ${task.key}`}
								title="Add subtask"
								onclick={startSubtask}
							>
								<PlusIcon class="size-3.5" />
							</Button>
							<TagPicker {task} />
							<Button
								variant="ghost"
								class="flex size-6 items-center justify-center rounded-md font-normal text-ink3 hover:bg-hover hover:text-ink"
								aria-label={`Rename ${task.key}`}
								onclick={startRename}
							>
								<PencilIcon class="size-3.5" />
							</Button>
						</span>
					{/if}
				</div>

				<TaskRowCells {task} {view} {today} {groupPill} statuses={statuses ?? []} />
				<div role="cell" class="flex justify-end">
					<RowMenu {task} onRename={startRename} {statuses} />
				</div>
			</div>
		{/snippet}
	</ContextMenu.Trigger>
	<ContextMenu.Content class="w-56">
		<TaskMenuItems kind="context" {task} {statuses} onRename={startRename} />
	</ContextMenu.Content>
</ContextMenu.Root>

{#each subtasks as subtask (subtask.id)}
	<TaskRow
		task={subtask}
		{view}
		{grid}
		{today}
		{zone}
		{statuses}
		{groupPill}
		selected={false}
		{selecting}
		onSelect={() => undefined}
		depth={depth + 1}
	/>
{/each}

{#if expanded && actions.addingSubtaskTo === task.id}
	<AddSubtaskRow parent={task} depth={depth + 1} />
{/if}
