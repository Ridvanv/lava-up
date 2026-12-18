<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';

	/** The Lava Up tile: lava gradient + flame. The only place the gradient is used. */
	export const brandMarkVariants = tv({
		base: [
			'inline-flex shrink-0 items-center justify-center bg-linear-to-br from-[#ff7a45] via-[#f0457a] to-lava',
			'text-white shadow-[0_6px_18px_rgba(240,69,122,.35)]'
		],
		variants: {
			size: {
				sm: 'size-7 rounded-md [&_svg]:size-3.5',
				default: 'size-9 rounded-lg [&_svg]:size-4'
			}
		},
		defaultVariants: { size: 'default' }
	});

	export type BrandMarkSize = VariantProps<typeof brandMarkVariants>['size'];
</script>

<script lang="ts">
	import FlameIcon from '@lucide/svelte/icons/flame';
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	type Props = WithElementRef<HTMLAttributes<HTMLSpanElement>> & { size?: BrandMarkSize };
	let { ref = $bindable(null), class: className, size, ...restProps }: Props = $props();
</script>

<span
	bind:this={ref}
	data-slot="brand-mark"
	role="img"
	aria-label="Lava Up"
	class={cn(brandMarkVariants({ size }), className)}
	{...restProps}
>
	<FlameIcon strokeWidth={2.25} aria-hidden="true" />
</span>
