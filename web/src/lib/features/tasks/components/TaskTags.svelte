<script lang="ts">
	import type { TagLabelResponse } from '@lavaup/sdk/rest';
	import { OverflowList } from '#lib/components/custom/overflow-list/index.js';

	/**
	 * A row's tags: as many as fit in the room the name cell leaves them, then a "+N" badge for the rest
	 * (the task page lists them all). They give way before the title does (higher flex shrink), and the row's
	 * hover actions never give way at all.
	 */
	let { tags }: { tags: readonly TagLabelResponse[] } = $props();

	const tint = (color: string) =>
		`color: ${color}; background: color-mix(in oklch, ${color} 16%, transparent)`;
</script>

<OverflowList
	items={tags}
	key={(tag: TagLabelResponse) => tag.id}
	name={(tag: TagLabelResponse) => tag.name}
	label="tags"
	shrink={3}
>
	{#snippet item(tag: TagLabelResponse)}
		<span
			class="max-w-24 truncate rounded px-1.5 py-px text-[11.5px]"
			style={tint(tag.color)}
			title={tag.name}
		>
			{tag.name}
		</span>
	{/snippet}
</OverflowList>
