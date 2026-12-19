<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';

	/** The Lava Up tile: the smiling purple flame (same art as the desktop app icon). */
	export const brandMarkVariants = tv({
		base: 'inline-block shrink-0 shadow-[0_6px_18px_rgba(147,51,234,.35)]',
		variants: {
			size: {
				sm: 'size-7 rounded-md',
				default: 'size-9 rounded-lg'
			}
		},
		defaultVariants: { size: 'default' }
	});

	export type BrandMarkSize = VariantProps<typeof brandMarkVariants>['size'];
</script>

<script lang="ts">
	import type { HTMLImgAttributes } from 'svelte/elements';
	import brandIcon from '#lib/assets/brand-icon.svg';
	import { cn, type WithElementRef } from '#lib/utils.js';

	type Props = WithElementRef<Omit<HTMLImgAttributes, 'src' | 'alt'>> & { size?: BrandMarkSize };
	let { ref = $bindable(null), class: className, size, ...restProps }: Props = $props();
</script>

<img
	bind:this={ref}
	data-slot="brand-mark"
	src={brandIcon}
	alt="Lava Up"
	draggable="false"
	class={cn(brandMarkVariants({ size }), className)}
	{...restProps}
/>
