<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import type { AiTestResponse } from '@lavaup/sdk/rest';
	import { cn } from '#lib/utils.js';

	let { test }: { test: AiTestResponse } = $props();
</script>

<p
	class={cn(
		'flex items-start gap-2 rounded-lg border px-3 py-2 text-[12.5px]',
		test.ok
			? 'border-emerald-500/30 bg-emerald-500/5 text-emerald-700 dark:text-emerald-400'
			: 'border-red-500/30 bg-red-500/5 text-red-600'
	)}
>
	{#if test.ok}<CircleCheckIcon class="mt-px size-4 shrink-0" />{:else}<CircleXIcon
			class="mt-px size-4 shrink-0"
		/>{/if}
	{test.message}
</p>
