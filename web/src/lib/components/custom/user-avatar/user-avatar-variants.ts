import { tv, type VariantProps } from 'tailwind-variants';

export const userAvatarVariants = tv({
	base: 'inline-flex shrink-0 items-center justify-center rounded-full font-semibold text-white ring-2 ring-panel select-none',
	variants: {
		size: { xs: 'size-5 text-[8.5px]', sm: 'size-6 text-[10px]', default: 'size-7 text-[11px]' }
	},
	defaultVariants: { size: 'xs' }
});

export type UserAvatarSize = VariantProps<typeof userAvatarVariants>['size'];

const TONES = ['bg-lava', 'bg-ok', 'bg-info', 'bg-warn', 'bg-bad', 'bg-rail-active'];

/** Stable colour per user id (the backend has no avatar colour yet). */
export function avatarTone(userId: string): string {
	let hash = 0;

	for (const char of userId) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;

	return TONES[hash % TONES.length] ?? 'bg-lava';
}
