<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CirclePlayIcon from '@lucide/svelte/icons/circle-play';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import { cn } from '#lib/utils.js';

	let { class: className }: { class?: string } = $props();

	// Fixed sample data: the visitor is not signed in, so nothing is loaded.
	const tabs = ['List', 'Board', 'Gantt', 'Sprint Reporting'];
	const rows = [
		{
			title: 'Feedback sprint 1 and 2',
			state: 'done',
			tag: 'frontend',
			people: ['bg-lava', 'bg-ok'],
			points: 5
		},
		{
			title: 'Set up CI pipeline caching',
			state: 'active',
			tag: 'backend',
			people: ['bg-info'],
			points: 3
		},
		{
			title: 'Configure SSO',
			state: 'todo',
			tag: 'backend',
			people: ['bg-lava', 'bg-warn', 'bg-bad'],
			points: 13
		},
		{ title: 'Knowledge Center – Modules', state: 'todo', tag: 'frontend', people: [], points: 2 }
	] as const;
</script>

<div
	aria-hidden="true"
	class={cn(
		'w-xl max-w-full overflow-hidden rounded-xl border border-line bg-panel shadow-[0_30px_80px_rgba(0,0,0,.55)]',
		className
	)}
>
	<div class="flex h-10 items-end gap-4 border-b border-line2 px-4 text-[13px]">
		{#each tabs as tab, index (tab)}
			<span
				class={cn(
					'pb-2.5',
					index === 0
						? 'font-medium text-ink shadow-[inset_0_-2px_0_var(--color-lava2)]'
						: 'text-ink2'
				)}
			>
				{tab}
			</span>
		{/each}
	</div>
	<div class="px-3 py-2">
		<span class="rounded bg-info/15 px-1.5 py-0.5 text-[11px] font-bold tracking-wide text-info">
			TO DO
		</span>
	</div>
	{#each rows as row (row.title)}
		<div class="flex h-10 items-center gap-2.5 border-t border-line2 px-4 text-[13px]">
			{#if row.state === 'done'}
				<CircleCheckIcon class="size-3.5 text-ok" />
			{:else if row.state === 'active'}
				<CirclePlayIcon class="size-3.5 text-warn" />
			{:else}
				<CircleDashedIcon class="size-3.5 text-info" />
			{/if}
			<span class="flex-1 truncate font-medium text-ink">{row.title}</span>
			<span class="rounded bg-info/15 px-1.5 py-px text-[11.5px] text-info">{row.tag}</span>
			<span class="flex w-18 justify-end -space-x-1.5">
				{#each row.people as color, index (index)}
					<span class={cn('size-5 rounded-full ring-2 ring-panel', color)}></span>
				{:else}
					<span class="size-5 rounded-full border border-dashed border-ink3"></span>
				{/each}
			</span>
			<span class="w-12 text-right text-[12px] text-ink3 tnum">{row.points} pts</span>
		</div>
	{/each}
</div>
