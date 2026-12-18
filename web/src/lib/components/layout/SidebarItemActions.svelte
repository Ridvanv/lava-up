<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { Snippet } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { cn } from '#lib/utils.js';

	/**
	 * Right side of a sidebar item (ClickUp): the count by default; on hover (or while the menu is open)
	 * a `+` and a `⋯` menu instead. The parent row needs the `group/item` class.
	 */
	type Props = {
		label: string;
		count?: number | null;
		addLabel?: string | null;
		onAdd?: (() => void) | null;
		menu: Snippet;
	};
	let { label, count = null, addLabel = null, onAdd = null, menu }: Props = $props();

	let menuOpen = $state(false);
</script>

<span class="pointer-events-none absolute inset-y-0 right-1.5 flex items-center">
	{#if count !== null}
		<span
			class={cn('pr-1 text-[12px] text-ink3 tnum group-hover/item:hidden', menuOpen && 'hidden')}
		>
			{count}
		</span>
	{/if}
	<span
		class={cn(
			'pointer-events-auto hidden items-center gap-0.5 group-focus-within/item:flex group-hover/item:flex',
			menuOpen && 'flex'
		)}
	>
		<DropdownMenu.Root bind:open={menuOpen}>
			<DropdownMenu.Trigger>
				{#snippet child({ props })}
					<Button
						{...props}
						variant="ghost"
						size="icon-xs"
						class="text-ink2 hover:bg-line hover:text-ink data-[state=open]:bg-line"
						aria-label={`More actions for ${label}`}
					>
						<EllipsisIcon />
					</Button>
				{/snippet}
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" side="right" class="w-56">
				{@render menu()}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
		{#if onAdd !== null && addLabel !== null}
			<Button
				variant="ghost"
				size="icon-xs"
				class="text-ink2 hover:bg-line hover:text-ink"
				aria-label={addLabel}
				title={addLabel}
				onclick={onAdd}
			>
				<PlusIcon />
			</Button>
		{/if}
	</span>
</span>
