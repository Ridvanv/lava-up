<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { title: string; description: string; actions?: Snippet; children: Snippet };
	let { title, description, actions, children }: Props = $props();
</script>

<svelte:head><title>{title} · Settings · Lava Up</title></svelte:head>

<div class="mx-auto flex w-full max-w-[920px] flex-col gap-6 px-4 pt-6 pb-16 sm:px-8 sm:pt-9">
	<header class="flex flex-wrap items-end justify-between gap-4">
		<div class="flex min-w-0 flex-col gap-1">
			<h1 class="text-[22px] leading-tight font-semibold text-ink">{title}</h1>
			<p class="max-w-[60ch] text-[13px] text-ink3">{description}</p>
		</div>
		{#if actions}<div class="flex items-center gap-2">{@render actions()}</div>{/if}
	</header>
	{@render children()}
</div>
