<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.ListProps = $props();
</script>

<!-- Underlined tabs (ClickUp): a bottom rule, the active tab marked by a primary bar. -->
<TabsPrimitive.List
	bind:ref
	data-slot="tabs-list"
	class={cn('inline-flex h-9 items-end gap-4 border-b border-line2 text-ink3', className)}
	{...restProps}
/>
