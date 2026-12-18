<script lang="ts">
	import { cn } from '#lib/utils.js';
	import { teamInitials } from './teams';

	// A team's mark: its initials on its colour, a rounded square (people are round).
	type Props = { name: string; color: string; size?: 'sm' | 'md' | 'lg'; class?: string };
	let { name, color, size = 'md', class: className }: Props = $props();

	const sizes = {
		sm: 'size-5 rounded text-[9.5px]',
		md: 'size-7 rounded-md text-[11px]',
		lg: 'size-10 rounded-lg text-[14px]'
	};
</script>

<span
	class={cn(
		'inline-flex shrink-0 items-center justify-center font-semibold text-white select-none',
		sizes[size],
		className
	)}
	style={`background: ${color}`}
	aria-hidden="true"
>
	{teamInitials(name)}
</span>
