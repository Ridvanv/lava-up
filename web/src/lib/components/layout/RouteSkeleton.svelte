<script lang="ts">
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { cn } from '#lib/utils.js';
	import type { RouteShape } from './route-shape';

	// The shape of the page being opened, while its data loads (ClickUp shows the layout at once).
	let { shape }: { shape: RouteShape } = $props();

	const bar = 'rounded-md bg-hover';
	/** Varied widths so the rows read as text, not as a grid of equal blocks. */
	const titles = [62, 48, 71, 55, 40, 66, 52, 58, 45, 69];
</script>

<div class="flex h-full min-h-0 flex-col" aria-busy="true" aria-label="Loading">
	<span class="sr-only" role="status">Loading…</span>
	{#if shape === 'task'}
		<div class="flex h-12 items-center gap-2 border-b border-line2 px-5">
			<Skeleton class={cn(bar, 'h-4 w-24')} />
			<Skeleton class={cn(bar, 'h-4 w-32')} />
			<Skeleton class={cn(bar, 'ml-auto h-7 w-24')} />
			<Skeleton class={cn(bar, 'h-7 w-20')} />
		</div>
		<div class="mx-auto grid w-full max-w-250 gap-5 px-10 py-8">
			<Skeleton class={cn(bar, 'h-6 w-28')} />
			<Skeleton class={cn(bar, 'h-9 w-2/3')} />
			<div class="grid gap-x-10 gap-y-3 lg:grid-cols-2">
				{#each Array.from({ length: 10 }, (_, index) => index) as index (index)}
					<div class="grid grid-cols-[9.5rem_1fr] items-center gap-2">
						<Skeleton class={cn(bar, 'h-4 w-24')} />
						<Skeleton class={cn(bar, 'h-6')} style={`width: ${String(titles[index] ?? 50)}%`} />
					</div>
				{/each}
			</div>
			<div class="grid gap-2 pt-4">
				<Skeleton class={cn(bar, 'h-4 w-full')} />
				<Skeleton class={cn(bar, 'h-4 w-11/12')} />
				<Skeleton class={cn(bar, 'h-4 w-3/5')} />
			</div>
		</div>
	{:else if shape === 'doc'}
		<div class="flex min-h-0 flex-1">
			<div class="hidden w-64 shrink-0 gap-2 border-r border-line2 p-4 md:grid md:content-start">
				<Skeleton class={cn(bar, 'mb-3 h-5 w-40')} />
				{#each titles.slice(0, 7) as width, index (index)}
					<Skeleton class={cn(bar, 'h-6')} style={`width: ${String(width + 25)}%`} />
				{/each}
			</div>
			<div class="mx-auto grid w-full max-w-205 content-start gap-4 px-10 py-14">
				<Skeleton class={cn(bar, 'h-10 w-1/2')} />
				<Skeleton class={cn(bar, 'h-4 w-48')} />
				{#each titles as width, index (index)}
					<Skeleton class={cn(bar, 'h-4')} style={`width: ${String(width + 30)}%`} />
				{/each}
			</div>
		</div>
	{:else}
		<div class="grid gap-3 px-6 pt-4">
			<div class="flex items-center gap-2">
				<Skeleton class={cn(bar, 'h-5 w-40')} />
				<Skeleton class={cn(bar, 'ml-auto h-7 w-24')} />
				<Skeleton class={cn(bar, 'h-7 w-20')} />
			</div>
			<div class="flex gap-3 border-b border-line2 pb-2">
				<Skeleton class={cn(bar, 'h-5 w-16')} />
				<Skeleton class={cn(bar, 'h-5 w-16')} />
				<Skeleton class={cn(bar, 'h-5 w-20')} />
			</div>
			<div class="flex gap-2">
				<Skeleton class={cn(bar, 'h-7 w-24')} />
				<Skeleton class={cn(bar, 'h-7 w-20')} />
				<Skeleton class={cn(bar, 'ml-auto h-7 w-48')} />
				<Skeleton class={cn(bar, 'h-7 w-20')} />
			</div>
		</div>
		<div class="grid gap-0 px-6 pt-4">
			<Skeleton class={cn(bar, 'mb-2 h-6 w-36')} />
			{#each titles as width, index (index)}
				<div class="flex h-10.5 items-center gap-3 border-b border-line2">
					<Skeleton class={cn(bar, 'size-4 rounded-full')} />
					<Skeleton class={cn(bar, 'h-4')} style={`width: ${String(width * 0.5)}%`} />
					{#if shape !== 'page' && shape !== 'automations'}
						<Skeleton class={cn(bar, 'ml-auto h-5 w-20')} />
						<Skeleton class={cn(bar, 'size-6 rounded-full')} />
						<Skeleton class={cn(bar, 'h-4 w-14')} />
						<Skeleton class={cn(bar, 'h-4 w-16')} />
						<Skeleton class={cn(bar, 'h-4 w-8')} />
					{:else}
						<Skeleton class={cn(bar, 'ml-auto h-5 w-9 rounded-full')} />
						<Skeleton class={cn(bar, 'h-4 w-20')} />
					{/if}
				</div>
			{/each}
		</div>
	{/if}
</div>
