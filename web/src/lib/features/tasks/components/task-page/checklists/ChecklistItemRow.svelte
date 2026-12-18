<script lang="ts">
	import XIcon from '@lucide/svelte/icons/x';
	import type { NestedChecklistItemResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { cn } from '#lib/utils.js';
	import InlineText from '../InlineText.svelte';

	// One checklist item: tick it, click the text to rename it, × on hover deletes it.
	type Props = {
		item: NestedChecklistItemResponse;
		canEdit: boolean;
		nested?: boolean;
		onToggle: (done: boolean) => void;
		onRename: (text: string) => void;
		onDelete: () => void;
	};
	let { item, canEdit, nested = false, onToggle, onRename, onDelete }: Props = $props();
</script>

<div
	class={cn(
		'group/item flex min-h-8 items-center gap-2 rounded-md pr-1 hover:bg-hover/60',
		nested ? 'pl-8' : 'pl-2'
	)}
>
	<Checkbox
		checked={item.done}
		disabled={!canEdit}
		aria-label={`Done: ${item.text}`}
		onCheckedChange={(checked: boolean) => onToggle(checked)}
	/>
	<div
		class={cn(
			'min-w-0 flex-1 text-[13px]',
			item.done && '[&_span]:text-ink3 [&_span]:line-through'
		)}
	>
		<InlineText value={item.text} label="Checklist item" disabled={!canEdit} onSave={onRename} />
	</div>
	{#if canEdit}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-ink3 opacity-0 group-hover/item:opacity-100 hover:text-ink focus-visible:opacity-100"
			aria-label={`Delete ${item.text}`}
			onclick={onDelete}
		>
			<XIcon />
		</Button>
	{/if}
</div>
