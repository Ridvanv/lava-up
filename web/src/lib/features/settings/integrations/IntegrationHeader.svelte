<script lang="ts">
	import type { Component } from 'svelte';
	import { cn } from '#lib/utils.js';

	type Props = {
		icon: Component;
		tone: string;
		name: string;
		description: string;
		connected: boolean;
		readonly?: boolean;
	};
	let { icon: Icon, tone, name, description, connected, readonly = false }: Props = $props();
</script>

<div class="flex min-w-0 items-start gap-3">
	<span class={cn('flex size-10 shrink-0 items-center justify-center rounded-xl text-white', tone)}>
		<Icon class="size-5" />
	</span>
	<div class="flex min-w-0 flex-col gap-0.5">
		<div class="flex flex-wrap items-center gap-2">
			<h2 class="text-[15px] font-semibold text-ink">{name}</h2>
			<span
				class={cn(
					'inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11px] font-medium',
					connected
						? 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400'
						: 'bg-card2 text-ink3'
				)}
			>
				<span class="size-1.5 rounded-full bg-current"></span>
				{connected ? (readonly ? 'Configured' : 'Connected') : 'Not connected'}
			</span>
		</div>
		<p class="text-[12.5px] text-ink3">{description}</p>
	</div>
</div>
