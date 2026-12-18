<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';

	type Props = { value: string; label: string; class?: string };
	let { value, label, class: className }: Props = $props();

	let copied = $state(false);

	async function copy(): Promise<void> {
		await navigator.clipboard.writeText(value);
		copied = true;
		setTimeout(() => (copied = false), 1600);
	}
</script>

<div
	class={cn(
		'flex h-9 min-w-0 items-center gap-2 rounded-lg border border-line bg-card2/50 pr-1 pl-3',
		className
	)}
>
	<code class="min-w-0 flex-1 truncate font-mono text-[12px] text-ink2" title={value}>{value}</code>
	<Button variant="ghost" size="icon-sm" aria-label="Copy {label}" onclick={copy}>
		{#if copied}<CheckIcon class="text-emerald-600" />{:else}<CopyIcon />{/if}
	</Button>
</div>
