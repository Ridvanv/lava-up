<script lang="ts">
	import { cn } from '#lib/utils.js';

	type Props = { name: string; color: string; size?: 'sm' | 'md' | 'lg'; class?: string };
	let { name, color, size = 'sm', class: className }: Props = $props();

	const letter = $derived((name.trim()[0] ?? 'W').toUpperCase());
</script>

<!-- The workspace's avatar: its initial on its colour (ClickUp's workspace tile). -->
<span
	aria-hidden="true"
	class={cn(
		'inline-flex shrink-0 items-center justify-center font-semibold text-white shadow-sm',
		size === 'sm' && 'size-7 rounded-md text-[13px]',
		size === 'md' && 'size-10 rounded-lg text-[17px]',
		size === 'lg' && 'size-16 rounded-xl text-[26px]',
		className
	)}
	style:background-color={color}
>
	{letter}
</span>
