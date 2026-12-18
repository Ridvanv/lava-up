import { tv, type VariantProps } from 'tailwind-variants';

export const fileUploadDropzoneVariants = tv({
	base: [
		'flex cursor-pointer flex-col items-center justify-center gap-1 rounded-md border border-dashed text-center',
		'text-ink3 transition-colors outline-none',
		'focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2',
		'data-[dragging=true]:border-lava data-[dragging=true]:bg-lava/5',
		'aria-disabled:pointer-events-none aria-disabled:opacity-50'
	],
	variants: {
		variant: {
			default: 'border-line bg-card2/40 hover:bg-hover',
			ghost: 'border-transparent hover:border-line'
		},
		size: {
			sm: 'min-h-10 px-3 py-2 text-[12px]',
			default: 'min-h-16 px-4 py-3 text-[13px]',
			lg: 'min-h-44 px-6 py-6 text-[13px]'
		}
	},
	defaultVariants: { variant: 'default', size: 'default' }
});

export type FileUploadDropzoneVariants = VariantProps<typeof fileUploadDropzoneVariants>;
