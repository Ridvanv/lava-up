<script lang="ts">
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import LockIcon from '@lucide/svelte/icons/lock';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import type { SprintViewState } from '../sprint-view-state.svelte';
	import { sumPoints } from '../sprint-list';

	// The header's points: where the sprint's points stand (done, in progress, to do) and a shortcut to
	// the tasks that still need an estimate.
	type Props = { tasks: readonly TaskResponse[]; view: SprintViewState; class?: string };
	let { tasks, view, class: className }: Props = $props();

	const total = $derived(sumPoints(tasks));
	const rows = $derived([
		{
			label: 'Done',
			tone: 'bg-ok',
			points: sumPoints(tasks.filter((task) => task.status.category === 'completed'))
		},
		{
			label: 'In progress',
			tone: 'bg-warn',
			points: sumPoints(tasks.filter((task) => task.status.category === 'active'))
		},
		{
			label: 'To do',
			tone: 'bg-info',
			points: sumPoints(tasks.filter((task) => task.status.category === 'not_started'))
		}
	]);
	const unestimated = $derived(tasks.filter((task) => task.story_points === null).length);
	const share = (points: number) => (total === 0 ? 0 : (points / total) * 100);
</script>

{#if view.pointsHidden}
	<span class={className} title="Sprint points are hidden from you">
		<LockIcon class="size-3.5" />Points hidden
	</span>
{:else}
	<Popover.Root>
		<Popover.Trigger class={className} aria-label={`${String(total)} points: show the breakdown`}>
			<HexagonIcon class="size-3.5" />{total} pts
		</Popover.Trigger>
		<Popover.Content align="start" class="grid w-72 gap-3 p-4">
			<div class="flex items-baseline justify-between">
				<h3 class="text-[13px] font-semibold text-ink">Sprint points</h3>
				<span class="text-[12px] text-ink3 tnum">{total} total</span>
			</div>
			<div class="flex h-2 overflow-hidden rounded-full bg-hover" aria-hidden="true">
				{#each rows as row (row.label)}
					<span class={row.tone} style={`width: ${String(share(row.points))}%`}></span>
				{/each}
			</div>
			<dl class="grid gap-1.5 text-[12.5px]">
				{#each rows as row (row.label)}
					<div class="flex items-center gap-2">
						<span class={`size-2 rounded-full ${row.tone}`}></span>
						<dt class="flex-1 text-ink2">{row.label}</dt>
						<dd class="text-ink tnum">{row.points} pts</dd>
					</div>
				{/each}
			</dl>
			{#if unestimated > 0}
				<Button
					variant="secondary"
					size="sm"
					aria-pressed={view.filter === 'unestimated'}
					onclick={() => view.toggleFilter('unestimated')}
				>
					{view.filter === 'unestimated'
						? 'Show all tasks'
						: `Show ${String(unestimated)} not estimated`}
				</Button>
			{/if}
		</Popover.Content>
	</Popover.Root>
{/if}
