<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import XIcon from '@lucide/svelte/icons/x';
	import type { Snippet } from 'svelte';

	// Floating bulk-action bar centred at the bottom of the content.
	type Props = { count: number; onClear: () => void; children: Snippet };
	let { count, onClear, children }: Props = $props();
</script>

{#if count > 0}
	<div
		role="toolbar"
		aria-label="Selected tasks"
		class="pointer-events-auto fixed bottom-6 left-1/2 z-40 flex -translate-x-1/2 animate-fade-up items-center gap-2 rounded-lg border border-line bg-card2 px-2 py-1.5 shadow-[0_16px_40px_rgba(0,0,0,.5)]"
	>
		<span class="rounded-md bg-lava px-2 py-1 text-[12px] font-semibold text-white tnum">
			{count} selected
		</span>
		{@render children()}
		<Button
			variant="ghost"
			class="flex size-7 items-center justify-center rounded-md font-normal text-ink2 hover:bg-hover hover:text-ink"
			aria-label="Clear selection (Esc)"
			onclick={onClear}
		>
			<XIcon class="size-4" />
		</Button>
	</div>
{/if}

<svelte:window
	onkeydown={(event: KeyboardEvent) => {
		if (event.key === 'Escape' && count > 0) onClear();
	}}
/>
