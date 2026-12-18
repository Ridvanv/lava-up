<script lang="ts">
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import {
		sprintPointSelection,
		totalPoints,
		type SprintPointSelection
	} from '../../sprint-points.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import PointsBreakdown from '../PointsBreakdown.svelte';
	import SprintPointOptions from '../SprintPointOptions.svelte';
	import { CELL_TRIGGER } from './cell-classes';

	let { task }: { task: TaskResponse } = $props();

	const actions = getTaskActions();
	/** Own estimate plus the subtasks' points (ClickUp's rolled-up sprint points). */
	const total = $derived(totalPoints(task));
	const rolled = $derived(task.subtask_points > 0);

	function save(points: SprintPointSelection): void {
		actions
			.setPoints(task, points)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the points.'))
			);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={cn(CELL_TRIGGER, 'tnum')}
		aria-label={`Sprint points of ${task.key}`}
		title={rolled
			? `${String(task.story_points ?? 0)} own + ${String(task.subtask_points)} from subtasks`
			: undefined}
	>
		<HexagonIcon class={cn('size-3.5 text-ink2', rolled && 'text-lava2')} />{total ?? '–'}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-48">
		<PointsBreakdown {task} />
		<SprintPointOptions selected={sprintPointSelection(task.story_points)} onSelect={save} />
	</DropdownMenu.Content>
</DropdownMenu.Root>
