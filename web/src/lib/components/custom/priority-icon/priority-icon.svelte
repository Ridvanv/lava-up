<script lang="ts">
	import FlagIcon from '@lucide/svelte/icons/flag';
	import type { TaskPriority } from '@lavaup/sdk/rest';
	import { PRIORITY_LABELS } from './priority-labels';
	import { cn } from '#lib/utils.js';

	type Props = { priority: TaskPriority | null; showLabel?: boolean; class?: string };
	let { priority, showLabel = true, class: className }: Props = $props();

	// urgent bad, high warn, normal info, low ink3; none = outline flag in ink3.
	const tone: Record<TaskPriority, string> = {
		urgent: 'text-bad fill-bad',
		high: 'text-warn fill-warn',
		normal: 'text-info fill-info',
		low: 'text-ink3 fill-ink3'
	};
</script>

<span
	data-slot="priority-icon"
	class={cn('relative inline-flex items-center gap-1.5 text-[13px] text-ink', className)}
>
	<FlagIcon
		class={cn('size-3.5', priority === null ? 'text-ink3' : tone[priority])}
		aria-hidden="true"
	/>
	{#if priority === null}
		<span class="sr-only">No priority</span>
	{:else if showLabel}
		{PRIORITY_LABELS[priority]}
	{/if}
</span>
