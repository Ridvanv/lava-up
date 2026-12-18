<script lang="ts">
	import CalendarCheckIcon from '@lucide/svelte/icons/calendar-check';
	import { resolve } from '$app/paths';
	import type { PlanningItemResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { formatRange } from '#lib/features/sprints/sprint-list.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { SPRINT_STAGE_LABELS, SPRINT_STAGE_TONES } from '../plan-sprint';
	import type { PlanningState } from '../planning-state.svelte';

	/** Where the work stands: in prep (with Plan), or its sprint's stage, project and dates. */
	type Props = { item: PlanningItemResponse; planning: PlanningState };
	let { item, planning }: Props = $props();

	const user = getUserProvider();
	// Work without a sprint is in prep once it has a (prep) checklist; other rows (SLA, team work)
	// show nothing until hovered, where Plan can still make a sprint of them.
	const prepping = $derived(item.sprint === null && item.task.checklist.total > 0);
	const stage = $derived(item.sprint?.status ?? 'prep');
	const tone = $derived(SPRINT_STAGE_TONES[stage]);
	const pill = $derived(
		`color: ${tone}; background: color-mix(in oklch, ${tone} 16%, transparent)`
	);
</script>

<div class="flex min-w-0 items-center gap-2 px-2.5">
	{#if item.sprint !== null || prepping}
		<span class="shrink-0 rounded px-1.5 py-0.5 text-[11.5px] font-medium tnum" style={pill}>
			{SPRINT_STAGE_LABELS[stage]}{#if prepping}
				{item.task.checklist.done}/{item.task.checklist.total}{/if}
		</span>
	{/if}
	{#if item.sprint !== null}
		<a
			href={resolve('/(protected)/sprints/[sprintId]', { sprintId: item.sprint.id })}
			class="min-w-0 truncate text-[12.5px] text-ink2 hover:text-ink hover:underline"
			title={`${item.sprint.workspace_name} › ${item.sprint.group_name} › ${item.sprint.name} (${formatRange(item.sprint.start_date, item.sprint.end_date)})`}
		>
			{item.sprint.group_name}
			<span class="text-ink3 tnum">
				· {formatRange(item.sprint.start_date, item.sprint.end_date)}
			</span>
		</a>
	{:else if user.can('sprints.manage')}
		<Button
			variant="outline"
			size="sm"
			class={cn(
				'h-7 gap-1 px-2 text-[12px]',
				!prepping && 'opacity-0 group-hover/row:opacity-100 focus-visible:opacity-100'
			)}
			onclick={() => (planning.toPlan = item)}
		>
			<CalendarCheckIcon class="size-3.5" /> Plan
		</Button>
		{#if prepping && item.task.start_date !== null && item.task.due_date !== null}
			<span class="truncate text-[12px] text-ink3 tnum">
				{formatRange(item.task.start_date, item.task.due_date)}
			</span>
		{/if}
	{/if}
</div>
