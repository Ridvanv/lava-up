<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let {
		ref = $bindable(null),
		class: className,
		...restProps
	}: TabsPrimitive.TriggerProps = $props();
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'-mb-px inline-flex h-9 cursor-pointer items-center gap-1.5 border-b-2 border-transparent px-0.5 text-[13px] font-medium whitespace-nowrap outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50 data-[state=active]:border-lava data-[state=active]:text-ink',
		className
	)}
	{...restProps}
/>
