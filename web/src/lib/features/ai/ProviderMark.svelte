<script lang="ts">
	import type { AiProvider } from '@lavaup/sdk/rest';
	import { cn } from '#lib/utils.js';

	let { provider, class: className = '' }: { provider: AiProvider; class?: string } = $props();

	const STYLE: { [K in AiProvider]: { letter: string; tone: string } } = {
		anthropic: { letter: 'A', tone: 'bg-[#d97757] text-white' },
		openai: { letter: 'O', tone: 'bg-ink text-panel' },
		groq: { letter: 'G', tone: 'bg-[#f55036] text-white' }
	};
	const style = $derived(STYLE[provider]);
</script>

<span
	class={cn(
		'grid size-7 shrink-0 place-items-center rounded-lg text-[13px] font-bold',
		style.tone,
		className
	)}
	aria-hidden="true"
>
	{style.letter}
</span>
