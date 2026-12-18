<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';

	let {
		open = $bindable(false),
		value = $bindable(),
		...restProps
	}: SelectPrimitive.RootProps = $props();
</script>

<!-- eslint-disable-next-line @typescript-eslint/consistent-type-assertions -- bits-ui types `value` per select type; the root passes it through. -->
<SelectPrimitive.Root bind:open bind:value={value as never} {...restProps} />
