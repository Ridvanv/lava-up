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
	} from '../../../sprint-points.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import PointsBreakdown from '../../PointsBreakdown.svelte';
	import SprintPointOptions from '../../SprintPointOptions.svelte';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// Sprint points: the same fixed scale as the Sprint points column (1, 2, 3, 5, 8, 13, or none) for the
	// task's own estimate; the shown number adds its subtasks' points (ClickUp's roll-up).
	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const actions = getTaskActions();
	const total = $derived(totalPoints(task));

	function save(points: SprintPointSelection): void {
		actions
			.setPoints(task, points)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the sprint points.'))
			);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={cn(FIELD_TRIGGER, 'tnum')} aria-label="Sprint points" {disabled}>
		{#if total === null}
			<span class={FIELD_EMPTY}>Empty</span>
		{:else}
			<HexagonIcon class="size-3.5 text-ink2" />{total}
			{#if task.subtask_points > 0}
				<span class="text-[12px] text-ink3">
					({task.story_points ?? 0} own + {task.subtask_points} from subtasks)
				</span>
			{/if}
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-48">
		<PointsBreakdown {task} />
		<SprintPointOptions selected={sprintPointSelection(task.story_points)} onSelect={save} />
	</DropdownMenu.Content>
</DropdownMenu.Root>
