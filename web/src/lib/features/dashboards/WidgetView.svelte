<script lang="ts">
	import type { StatusCategory, WidgetData } from '@lavaup/sdk/rest';
	import { resolve } from '$app/paths';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { cn } from '#lib/utils.js';
	import { formatSeconds } from './widgets';

	let { data }: { data: WidgetData } = $props();

	const CATEGORY: Record<StatusCategory, { label: string; color: string }> = {
		not_started: { label: 'Not started', color: 'var(--color-ink3, #6b7280)' },
		active: { label: 'In progress', color: '#3b82f6' },
		completed: { label: 'Done', color: '#22c55e' },
		cancelled: { label: 'Cancelled', color: '#a1a1aa' }
	};
	const ORDER: StatusCategory[] = ['not_started', 'active', 'completed', 'cancelled'];
	const max = (values: readonly number[]) => Math.max(1, ...values);
	const PRIORITY: Record<string, string> = {
		urgent: 'text-red-400',
		high: 'text-orange-400',
		normal: 'text-blue-400',
		low: 'text-ink3'
	};

	/** The burndown as SVG paths in a 0–100 × 0–40 box. */
	const burndown = $derived.by(() => {
		if (data.kind !== 'sprint_burndown' || data.series.length === 0) return null;
		const usePoints = data.total_points > 0;
		const total = usePoints ? data.total_points : data.total_tasks;
		const values = data.series.map((point) =>
			usePoints ? point.remaining_points : point.remaining_tasks
		);
		const top = max([total, ...values]);
		const step = data.series.length > 1 ? 100 / (data.series.length - 1) : 100;
		const line = values
			.map(
				(value, index) =>
					`${index === 0 ? 'M' : 'L'}${(index * step).toFixed(2)},${(40 - (value / top) * 38).toFixed(2)}`
			)
			.join(' ');
		const last = values.at(-1) ?? 0;

		return {
			line,
			area: `${line} L${((values.length - 1) * step).toFixed(2)},40 L0,40 Z`,
			ideal: `M0,${(40 - (total / top) * 38).toFixed(2)} L100,40`,
			unit: usePoints ? 'points' : 'tasks',
			total,
			left: last,
			first: data.series[0]?.date ?? '',
			lastDay: data.series.at(-1)?.date ?? ''
		};
	});
	const day = (iso: string) =>
		new Date(`${iso}T00:00:00`).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
</script>

{#if data.kind === 'status_breakdown' && data.group_by === 'category'}
	{@const tasks = data.progress.tasks}
	{@const all = ORDER.reduce((sum, key) => sum + tasks[key], 0)}
	<div class="grid gap-4">
		<div class="flex items-end gap-3">
			<span class="text-[32px] leading-none font-semibold text-ink tnum">
				{tasks.percent ?? 0}%
			</span>
			<span class="pb-1 text-[12.5px] text-ink3">done · {all} tasks</span>
		</div>
		<div class="flex h-2.5 overflow-hidden rounded-full bg-card2">
			{#each ORDER as key (key)}
				{#if tasks[key] > 0}
					<span
						style:width="{(tasks[key] / Math.max(1, all)) * 100}%"
						style:background={CATEGORY[key].color}
					></span>
				{/if}
			{/each}
		</div>
		<ul class="grid grid-cols-1 gap-x-5 gap-y-2 @sm:grid-cols-2">
			{#each ORDER as key (key)}
				<li class="flex items-center gap-2 text-[12.5px]">
					<span class="size-2.5 rounded-sm" style:background={CATEGORY[key].color}></span>
					<span class="truncate text-ink2">{CATEGORY[key].label}</span>
					<span class="ml-auto text-ink tnum">{tasks[key]}</span>
					<span class="w-14 text-right whitespace-nowrap text-ink3 tnum">
						{data.progress.points[key]} pts
					</span>
				</li>
			{/each}
		</ul>
	</div>
{:else if data.kind === 'status_breakdown'}
	{@const top = max(data.rows.map((row) => row.task_count))}
	<ul class="grid gap-2.5">
		{#each data.rows as row (row.status_id)}
			<li
				class="grid grid-cols-[minmax(0,8rem)_minmax(3rem,1fr)_auto] items-center gap-3 text-[12.5px]"
			>
				<span class="truncate text-ink2">{row.name}</span>
				<span class="h-2 overflow-hidden rounded-full bg-card2">
					<span
						class="block h-full rounded-full"
						style:width="{(row.task_count / top) * 100}%"
						style:background={CATEGORY[row.category].color}
					></span>
				</span>
				<span class="text-right whitespace-nowrap text-ink tnum">
					{row.task_count} <span class="text-ink3">· {row.points} pts</span>
				</span>
			</li>
		{:else}
			<li class="text-[12.5px] text-ink3">No tasks yet.</li>
		{/each}
	</ul>
{:else if data.kind === 'workload'}
	{@const top = max(data.rows.map((row) => row.open_tasks))}
	<ul class="grid gap-2.5">
		{#each data.rows as row (row.user_id ?? 'none')}
			<li
				class="grid grid-cols-[minmax(0,9rem)_minmax(3rem,1fr)_auto] items-center gap-3 text-[12.5px]"
			>
				<span class="flex min-w-0 items-center gap-2">
					{#if row.user_id !== null}
						<UserAvatar userId={row.user_id} name={row.display_name} size="xs" />
					{:else}
						<span class="size-5 rounded-full border border-dashed border-line"></span>
					{/if}
					<span class="truncate text-ink2">{row.display_name}</span>
				</span>
				<span class="h-2 overflow-hidden rounded-full bg-card2">
					<span
						class="block h-full rounded-full bg-lava"
						style:width="{(row.open_tasks / top) * 100}%"
					></span>
				</span>
				<span class="text-right whitespace-nowrap text-ink tnum">
					{row.open_tasks} <span class="text-ink3">· {row.open_points} pts</span>
				</span>
			</li>
		{:else}
			<li class="text-[12.5px] text-ink3">Nobody has open work.</li>
		{/each}
	</ul>
{:else if data.kind === 'sprint_burndown'}
	{#if burndown === null}
		<p class="text-[12.5px] text-ink3">The sprint has no dates yet.</p>
	{:else}
		<div class="grid h-full grid-rows-[auto_1fr_auto] gap-2">
			<p class="text-[12.5px] text-ink2">
				<span class="text-[20px] font-semibold text-ink tnum">{burndown.left}</span>
				of {burndown.total}
				{burndown.unit} left · {data.name}
			</p>
			<svg
				viewBox="0 0 100 40"
				preserveAspectRatio="none"
				class="h-full min-h-24 w-full overflow-visible"
				role="img"
				aria-label="Burndown chart"
			>
				<path
					d={burndown.ideal}
					fill="none"
					stroke="currentColor"
					class="text-ink3"
					stroke-width="1"
					stroke-dasharray="2 2"
					vector-effect="non-scaling-stroke"
				/>
				<path d={burndown.area} class="fill-lava/12" />
				<path
					d={burndown.line}
					fill="none"
					class="stroke-lava"
					stroke-width="2"
					vector-effect="non-scaling-stroke"
				/>
			</svg>
			<div class="flex justify-between text-[11px] text-ink3">
				<span>{day(burndown.first)}</span><span>Dashed: ideal</span><span>
					{day(burndown.lastDay)}
				</span>
			</div>
		</div>
	{/if}
{:else if data.kind === 'time_tracked'}
	{@const rows =
		data.group_by === 'user'
			? data.by_user.map((row) => ({
					id: row.user_id,
					name: row.user_name,
					seconds: row.seconds,
					person: true
				}))
			: data.by_epic.map((row) => ({
					id: row.epic_id ?? 'none',
					name: row.name,
					seconds: row.seconds,
					person: false
				}))}
	{@const top = max(rows.map((row) => row.seconds))}
	<div class="grid gap-4">
		<div class="flex items-end gap-6">
			<div>
				<p class="text-[24px] leading-none font-semibold text-ink tnum">
					{formatSeconds(data.spent_seconds)}
				</p>
				<p class="mt-1 text-[11.5px] text-ink3">tracked</p>
			</div>
			<div>
				<p class="text-[24px] leading-none font-semibold text-ink2 tnum">
					{formatSeconds(data.estimate_minutes * 60)}
				</p>
				<p class="mt-1 text-[11.5px] text-ink3">estimated</p>
			</div>
		</div>
		<ul class="grid gap-2">
			{#each rows as row (row.id)}
				<li
					class="grid grid-cols-[minmax(0,9rem)_minmax(3rem,1fr)_auto] items-center gap-3 text-[12.5px]"
				>
					<span class="flex min-w-0 items-center gap-2">
						{#if row.person}<UserAvatar userId={row.id} name={row.name} size="xs" />{/if}
						<span class="truncate text-ink2">{row.name}</span>
					</span>
					<span class="h-2 overflow-hidden rounded-full bg-card2">
						<span
							class="block h-full rounded-full bg-sky-500"
							style:width="{(row.seconds / top) * 100}%"
						></span>
					</span>
					<span class="w-16 text-right text-ink tnum">{formatSeconds(row.seconds)}</span>
				</li>
			{:else}
				<li class="text-[12.5px] text-ink3">No time tracked yet.</li>
			{/each}
		</ul>
	</div>
{:else if data.kind === 'custom_field_summary'}
	<div class="grid gap-3">
		{#each data.numbers as number (number.field_id)}
			<div class="grid grid-cols-3 gap-3">
				<div>
					<p class="text-[20px] font-semibold text-ink tnum">{number.sum.toLocaleString()}</p>
					<p class="text-[11.5px] text-ink3">Sum of {number.name}</p>
				</div>
				<div>
					<p class="text-[20px] font-semibold text-ink tnum">
						{number.average.toLocaleString(undefined, { maximumFractionDigits: 1 })}
					</p>
					<p class="text-[11.5px] text-ink3">Average</p>
				</div>
				<div>
					<p class="text-[20px] font-semibold text-ink tnum">{number.value_count}</p>
					<p class="text-[11.5px] text-ink3">Tasks with a value</p>
				</div>
			</div>
		{/each}
		{#if data.dropdowns.length > 0}
			{@const top = max(data.dropdowns.map((option) => option.count))}
			<ul class="grid gap-2">
				{#each data.dropdowns as option (option.option_id)}
					<li
						class="grid grid-cols-[minmax(0,8rem)_minmax(3rem,1fr)_auto] items-center gap-3 text-[12.5px]"
					>
						<span class="truncate text-ink2">{option.option_name}</span>
						<span class="h-2 overflow-hidden rounded-full bg-card2">
							<span
								class="block h-full rounded-full bg-violet-500"
								style:width="{(option.count / top) * 100}%"
							></span>
						</span>
						<span class="text-ink tnum">{option.count}</span>
					</li>
				{/each}
			</ul>
		{/if}
		{#if data.numbers.length === 0 && data.dropdowns.length === 0}<p
				class="text-[12.5px] text-ink3"
			>
				No values yet.
			</p>{/if}
	</div>
{:else if data.kind === 'task_list'}
	<ul class="-mx-2 grid">
		{#each data.tasks as task (task.id)}
			<li>
				<a
					href={resolve('/(protected)/tasks/[taskId]', { taskId: task.id })}
					class="flex items-center gap-3 rounded-md px-2 py-1.5 text-[13px] hover:bg-hover"
				>
					<span class="w-16 shrink-0 font-mono text-[11.5px] text-ink3">{task.key}</span>
					<span class="min-w-0 flex-1 truncate text-ink">{task.title}</span>
					{#if task.priority}<span class={cn('text-[11.5px] capitalize', PRIORITY[task.priority])}>
							{task.priority}
						</span>{/if}
					{#if task.due_date}<span class="w-14 text-right text-[11.5px] text-ink3 tnum">
							{day(task.due_date)}
						</span>{/if}
				</a>
			</li>
		{:else}
			<li class="px-2 text-[12.5px] text-ink3">No tasks match.</li>
		{/each}
	</ul>
{:else}
	<p class="text-[13.5px] leading-relaxed whitespace-pre-wrap text-ink2">{data.markdown}</p>
{/if}
