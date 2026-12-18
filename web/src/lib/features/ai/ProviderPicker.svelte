<script lang="ts">
	import type { AiProvider } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';
	import ProviderMark from './ProviderMark.svelte';
	import { PROVIDERS } from './ai-options';

	type Props = {
		value: AiProvider;
		/** The provider that is saved and working, marked with a green dot. */
		connected: AiProvider | null;
		onPick: (provider: AiProvider) => void;
	};
	let { value, connected, onPick }: Props = $props();
</script>

<section class="flex flex-col gap-2.5">
	<h3 class="text-[12px] font-semibold tracking-wide text-ink3 uppercase">Provider</h3>
	<div class="grid grid-cols-3 gap-2" role="radiogroup" aria-label="AI provider">
		{#each PROVIDERS as option (option.id)}
			<Button
				variant="outline"
				role="radio"
				aria-checked={value === option.id}
				class={cn(
					'relative h-auto flex-col items-start gap-2 rounded-xl border-line bg-app p-3 text-left font-normal hover:border-ink3/50 dark:border-line dark:bg-app dark:hover:bg-hover',
					value === option.id &&
						'border-lava bg-lava/10 ring-2 ring-lava/25 hover:border-lava dark:border-lava dark:bg-lava/10 dark:hover:bg-lava/15'
				)}
				onclick={() => onPick(option.id)}
			>
				<ProviderMark provider={option.id} />
				<span class="flex flex-col">
					<span class="text-[13px] font-semibold text-ink">{option.name}</span>
					<span class="text-[11.5px] text-ink3">{option.company}</span>
				</span>
				{#if connected === option.id}
					<span
						class="absolute top-2.5 right-2.5 size-2 rounded-full bg-emerald-500"
						title="Connected"
					></span>
				{/if}
			</Button>
		{/each}
	</div>
</section>
