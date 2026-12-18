<script lang="ts">
	import type { Snippet } from 'svelte';
	import * as Card from '#lib/components/ui/card/index.js';
	import { cn } from '#lib/utils.js';

	// A settings section, built on shadcn Card: title and description in the header, an optional
	// action on the right, the body, and an optional footer for the section's buttons.
	type Props = {
		title?: string;
		description?: string;
		aside?: Snippet;
		footer?: Snippet;
		children: Snippet;
		class?: string;
	};
	let { title, description, aside, footer, children, class: className }: Props = $props();
</script>

<Card.Root class={cn('gap-0 border-line bg-panel py-0 ring-line', className)}>
	{#if title !== undefined}
		<Card.Header class="border-b border-line2 px-5 py-4 [.border-b]:pb-4">
			<Card.Title class="text-[14.5px] font-semibold text-ink">{title}</Card.Title>
			{#if description !== undefined}
				<Card.Description class="text-[12.5px] text-ink3">{description}</Card.Description>
			{/if}
			{#if aside}<Card.Action>{@render aside()}</Card.Action>{/if}
		</Card.Header>
	{/if}
	<Card.Content class="px-5 py-4">{@render children()}</Card.Content>
	{#if footer}
		<Card.Footer class="justify-end gap-2 border-line2 bg-card2/40 px-5 py-3">
			{@render footer()}
		</Card.Footer>
	{/if}
</Card.Root>
