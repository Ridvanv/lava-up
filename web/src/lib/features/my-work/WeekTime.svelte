<script lang="ts">
	import type { MyTotalsResponse, TimeEntryResponse } from '@lavaup/sdk/rest';
	import { resolve } from '$app/paths';
	import * as Card from '#lib/components/ui/card/index.js';
	import { cn } from '#lib/utils.js';
	import { formatSeconds, weekDays } from './my-work';

	type Props = {
		totals: MyTotalsResponse | null;
		entries: readonly TimeEntryResponse[];
		weekFrom: string;
		today: string;
	};
	let { totals, entries, weekFrom, today }: Props = $props();

	const WEEKDAY = new Intl.DateTimeFormat('en-US', { weekday: 'short', timeZone: 'UTC' });
	const TIME = new Intl.DateTimeFormat('en-US', {
		weekday: 'short',
		hour: 'numeric',
		minute: '2-digit'
	});
	const days = $derived(weekDays(weekFrom, totals?.days ?? []));
	const total = $derived(days.reduce((sum, day) => sum + day.seconds, 0));
	const peak = $derived(Math.max(3600, ...days.map((day) => day.seconds)));
	const topTasks = $derived(
		(totals?.tasks ?? []).toSorted((left, right) => right.seconds - left.seconds).slice(0, 5)
	);
</script>

<Card.Root class="border-line bg-card2/60">
	<Card.Header>
		<Card.Title class="text-[14px]">Time this week</Card.Title>
		<Card.Description>What you tracked since Monday.</Card.Description>
		<Card.Action>
			<span class="text-[20px] font-semibold text-ink tnum">{formatSeconds(total)}</span>
		</Card.Action>
	</Card.Header>
	<Card.Content class="flex flex-col gap-5">
		<div
			class="grid h-28 grid-cols-7 items-end gap-2"
			role="list"
			aria-label="Tracked time per day"
		>
			{#each days as day (day.day)}
				<div class="flex h-full flex-col items-center justify-end gap-1" role="listitem">
					<span class="text-[10.5px] text-ink3 tnum">
						{day.seconds > 0 ? formatSeconds(day.seconds) : ''}
					</span>
					<div
						class={cn(
							'w-full max-w-9 rounded-t-md bg-lava/70',
							day.seconds === 0 && 'bg-line2',
							day.day === today && 'bg-lava'
						)}
						style={`height: ${String(Math.max(4, (day.seconds / peak) * 72))}px`}
						title={`${day.day}: ${formatSeconds(day.seconds)}`}
					></div>
					<span class={cn('text-[11px] text-ink3', day.day === today && 'font-semibold text-ink')}>
						{WEEKDAY.format(new Date(`${day.day}T00:00:00Z`))}
					</span>
				</div>
			{/each}
		</div>

		{#if topTasks.length > 0}
			<div>
				<h3 class="mb-1.5 text-[11.5px] font-semibold tracking-wide text-ink3 uppercase">
					Most time on
				</h3>
				<ul class="flex flex-col">
					{#each topTasks as item (item.task_id)}
						<li>
							<a
								href={resolve('/(protected)/tasks/[taskId]', { taskId: item.task_id })}
								class="flex h-8 items-center gap-2 rounded-md px-1 text-[13px] hover:bg-hover/60"
							>
								<span class="font-mono text-[11.5px] text-ink3">{item.task_key}</span>
								<span class="truncate text-ink">{item.task_title}</span>
								<span class="ml-auto text-ink2 tnum">{formatSeconds(item.seconds)}</span>
							</a>
						</li>
					{/each}
				</ul>
			</div>
		{/if}

		{#if entries.length > 0}
			<div>
				<h3 class="mb-1.5 text-[11.5px] font-semibold tracking-wide text-ink3 uppercase">
					Recent entries
				</h3>
				<ul class="flex flex-col divide-y divide-line2">
					{#each entries.slice(0, 6) as entry (entry.id)}
						<li class="flex h-8 items-center gap-2 text-[12.5px]">
							<span class="w-24 shrink-0 text-ink3">{TIME.format(new Date(entry.started_at))}</span>
							<span class="truncate text-ink2">{entry.task_title}</span>
							<span class="ml-auto text-ink tnum">
								{entry.duration_seconds === null
									? 'Running'
									: formatSeconds(entry.duration_seconds)}
							</span>
						</li>
					{/each}
				</ul>
			</div>
		{:else if total === 0}
			<p class="text-center text-[13px] text-ink3">
				No time tracked this week. Start a timer from any task.
			</p>
		{/if}
	</Card.Content>
</Card.Root>
