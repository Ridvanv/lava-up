<script lang="ts">
	import { cn } from '#lib/utils.js';
	import { useEmojiCatalog } from './emoji-catalog.svelte';
	import { emojiKey } from './emoji-text';
	import FluentEmoji from './FluentEmoji.svelte';

	// Any emoji text (e.g. a status emoji) drawn as its Fluent image when the catalog knows it.
	type Props = { glyph: string; class?: string };
	let { glyph, class: className }: Props = $props();

	const catalog = useEmojiCatalog();
	const id = $derived(catalog.ids.get(emojiKey(glyph)) ?? null);
</script>

{#if id !== null}<FluentEmoji {id} {glyph} class={className} />{:else}<span
		class={cn('inline-flex items-center justify-center leading-none', className)}
	>
		{glyph}
	</span>{/if}
