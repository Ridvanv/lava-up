<script lang="ts">
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { totalPoints } from '../sprint-points.js';

	// Above the point scale when subtasks are estimated: what the shown number is made of. Picking a
	// value sets only the task's own estimate; the subtasks' points always add to it (ClickUp).
	let { task }: { task: TaskResponse } = $props();
</script>

{#if task.subtask_points > 0}
	<div class="grid gap-0.5 px-2 py-1.5 text-[12px] text-ink3 tnum">
		<span class="flex justify-between">Own estimate <span>{task.story_points ?? '–'}</span></span>
		<span class="flex justify-between">From subtasks <span>{task.subtask_points}</span></span>
		<span class="flex justify-between font-medium text-ink2">
			Total <span>{totalPoints(task)}</span>
		</span>
	</div>
	<DropdownMenu.Separator />
	<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
		Own estimate
	</DropdownMenu.Label>
{/if}
