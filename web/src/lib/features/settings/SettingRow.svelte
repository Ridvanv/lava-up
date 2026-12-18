<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { label: string; hint?: string; for?: string; children: Snippet };
	let { label, hint, for: htmlFor, children }: Props = $props();
</script>

<!-- One setting: label and hint on the left, the control on the right (stacks on phones). -->
<div
	class="grid gap-2 border-b border-line2 py-4 first:pt-0 last:border-b-0 last:pb-0 sm:grid-cols-[220px_1fr] sm:gap-6"
>
	<div class="flex flex-col gap-0.5">
		<label for={htmlFor} class="text-[13px] font-medium text-ink">{label}</label>
		{#if hint !== undefined}<p class="text-[12px] text-ink3">{hint}</p>{/if}
	</div>
	<div class="min-w-0">{@render children()}</div>
</div>
