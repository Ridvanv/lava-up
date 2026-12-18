<script lang="ts">
	import { cn } from '#lib/utils.js';
	import { emojiSrc } from './emoji-catalog.svelte';

	type Props = { id: string; glyph: string; name?: string; class?: string };
	let { id, glyph, name, class: className }: Props = $props();
	let failed = $state(false);
</script>

{#if failed}<span class={cn('inline-block text-center leading-none', className)}>
		{glyph}
	</span>{:else}<img
		src={emojiSrc(id)}
		alt={glyph}
		title={name}
		loading="lazy"
		decoding="async"
		draggable="false"
		class={cn('inline-block object-contain select-text', className)}
		onerror={() => (failed = true)}
	/>{/if}
