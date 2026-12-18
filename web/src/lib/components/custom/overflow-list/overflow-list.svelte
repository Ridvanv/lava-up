<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/utils.js';
	import { fitCount } from './fit';

	/**
	 * A one-line list that shows only the items that fit in full and collapses the rest into "+N".
	 *
	 * Every item is also rendered once in an invisible measuring row, so the list knows each item's
	 * natural width and the badge's. Its own width does not depend on what it shows: it asks the flex
	 * row for its natural width (`flex-basis`) and gives way like any flex item (`shrink`) down to the
	 * badge's width. A ResizeObserver on both rows recomputes the split when the cell, the window, the
	 * items or the fonts change, so no item is ever clipped.
	 */
	type Props = {
		items: readonly T[];
		key: (item: T) => string;
		item: Snippet<[T]>;
		/** An item's name, for the badge's accessible label. */
		name: (item: T) => string;
		/** What the items are, for the badge's label ("2 more tags: …"). */
		label: string;
		/** Space between items (px). */
		gap?: number;
		/** Flex shrink factor against the row's other items (higher gives way sooner). */
		shrink?: number;
		class?: string;
	};

	let { items, key, item, name, label, gap = 6, shrink = 1, class: className }: Props = $props();

	let root = $state<HTMLElement | null>(null);
	let measurer = $state<HTMLElement | null>(null);
	let natural = $state(0);
	let badgeWidth = $state(0);
	let shown = $state(0);

	const hidden = $derived(items.slice(shown));

	function measure(): void {
		if (root === null || measurer === null) return;

		const cells = Array.from(measurer.children);
		const badge = cells.pop();
		const widths = cells.map((cell) => cell.getBoundingClientRect().width);

		badgeWidth = badge?.getBoundingClientRect().width ?? 0;
		natural = widths.reduce((sum, width) => sum + width, 0) + gap * Math.max(widths.length - 1, 0);
		shown = fitCount(widths, root.getBoundingClientRect().width, gap, badgeWidth);
	}

	$effect(() => {
		// Reading `items` re-runs this when the list changes, even if the measuring row keeps its size.
		if (items.length === 0 || root === null || measurer === null) return;

		measure();

		const observer = new ResizeObserver(measure);

		observer.observe(root);
		observer.observe(measurer);

		return () => observer.disconnect();
	});

	const badgeClass =
		'inline-flex h-5 shrink-0 items-center rounded bg-hover px-1.5 text-[11px] font-semibold text-ink2 tnum';
</script>

{#if items.length > 0}
	<div
		bind:this={root}
		class={cn('relative flex min-w-0 items-center', className)}
		style={`gap: ${String(gap)}px; flex: 0 ${String(shrink)} ${String(natural)}px; min-width: ${String(Math.min(badgeWidth, natural))}px`}
	>
		{#each items.slice(0, shown) as entry (key(entry))}
			<span class="flex shrink-0">{@render item(entry)}</span>
		{/each}
		{#if hidden.length > 0}
			<span
				class={badgeClass}
				aria-label={`${String(hidden.length)} more ${label}: ${hidden.map(name).join(', ')}`}
			>
				+{hidden.length}
			</span>
		{/if}

		<!-- Measuring row: same items, never seen, never focused, unconstrained by the cell. -->
		<div
			aria-hidden="true"
			class="pointer-events-none invisible absolute top-0 left-0 h-0 w-0 overflow-hidden"
		>
			<div bind:this={measurer} inert class="flex w-max" style={`gap: ${String(gap)}px`}>
				{#each items as entry (key(entry))}
					<span class="flex shrink-0">{@render item(entry)}</span>
				{/each}
				<span class={badgeClass}>+{items.length}</span>
			</div>
		</div>
	</div>
{/if}
