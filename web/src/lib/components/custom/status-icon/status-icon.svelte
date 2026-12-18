<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import CircleDotIcon from '@lucide/svelte/icons/circle-dot';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import type { StatusCategory } from '@lavaup/sdk/rest';
	import { cn } from '#lib/utils.js';

	type Props = { category: StatusCategory; color?: string | null; class?: string; label?: string };
	let { category, color = null, class: className, label }: Props = $props();

	// A group's own status colour overrides the category token.
	const tokenClass: Record<StatusCategory, string> = {
		not_started: 'text-info',
		active: 'text-warn',
		completed: 'text-ok',
		cancelled: 'text-ink3'
	};
	const Icon = $derived(
		{
			not_started: CircleDashedIcon,
			active: CircleDotIcon,
			completed: CircleCheckIcon,
			cancelled: CircleXIcon
		}[category]
	);
</script>

<Icon
	data-slot="status-icon"
	class={cn('size-4 shrink-0', color === null && tokenClass[category], className)}
	style={color === null ? undefined : `color: ${color}`}
	aria-label={label}
	aria-hidden={label === undefined}
	strokeWidth={2}
/>
