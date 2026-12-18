<script lang="ts">
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { cn } from '#lib/utils.js';

	// Placeholder rows while a list loads: a leading dot or avatar, a line of text, and trailing cells.
	type Props = {
		rows?: number;
		/** A round avatar instead of a status dot. */
		avatar?: boolean;
		/** Trailing cell widths in px (table columns); none for a plain list. */
		cells?: readonly number[];
		class?: string;
	};
	let { rows = 5, avatar = false, cells = [], class: className }: Props = $props();

	const WIDTHS = [62, 48, 71, 55, 40, 66, 52, 58];
</script>

<div class={cn('grid', className)} aria-busy="true">
	<span class="sr-only" role="status">Loading…</span>
	{#each Array.from({ length: rows }, (_, index) => index) as index (index)}
		<div class="flex h-[42px] items-center gap-3 border-b border-line2 px-3 last:border-b-0">
			<Skeleton class={cn('shrink-0 rounded-full bg-hover', avatar ? 'size-6' : 'size-4')} />
			<Skeleton
				class="h-3.5 rounded-md bg-hover"
				style={`width: ${String(WIDTHS[index % WIDTHS.length] ?? 50)}%`}
			/>
			{#each cells as width, cell (cell)}
				<Skeleton
					class={cn('h-3.5 shrink-0 rounded-md bg-hover', cell === 0 && 'ml-auto')}
					style={`width: ${String(width)}px`}
				/>
			{/each}
		</div>
	{/each}
</div>
