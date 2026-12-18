<script lang="ts">
	import ZapIcon from '@lucide/svelte/icons/zap';
	import type { Snippet } from 'svelte';
	import { automationsHref } from './automation-links';

	// The breadcrumb bar of the automation pages: Space / ⚡ Automations [/ page], actions on the right.
	type Props = {
		space: { readonly id: string; readonly name: string };
		/** The current page under Automations ("New automation", a rule's name); none on the manager. */
		current?: string | null;
		actions?: Snippet;
	};
	let { space, current = null, actions }: Props = $props();
</script>

<header
	class="flex min-h-12 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-b border-line2 px-6 py-2"
>
	<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
		<span
			class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
			aria-hidden="true"
		>
			{space.name.slice(0, 1).toUpperCase()}
		</span>
		<span class="truncate text-ink2">{space.name}</span>
		<span class="text-ink3">/</span>
		<ZapIcon class="size-4 text-ink2" />
		{#if current === null}
			<h1 class="text-[15px] font-semibold text-ink">Automations</h1>
		{:else}
			<a href={automationsHref(space.id)} class="text-ink2 hover:text-ink">Automations</a>
			<span class="text-ink3">/</span>
			<h1 class="truncate text-[15px] font-semibold text-ink">{current}</h1>
		{/if}
	</nav>
	{#if actions !== undefined}
		<div class="ml-auto flex items-center gap-2">{@render actions()}</div>
	{/if}
</header>
