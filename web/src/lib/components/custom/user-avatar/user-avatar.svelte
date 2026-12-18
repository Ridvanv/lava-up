<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { initials } from '#lib/components/layout/initials.js';
	import { cn, type WithElementRef } from '#lib/utils.js';
	import { avatarTone, userAvatarVariants, type UserAvatarSize } from './user-avatar-variants';

	type Props = WithElementRef<HTMLAttributes<HTMLSpanElement>> & {
		userId: string;
		name: string;
		size?: UserAvatarSize;
	};
	let {
		ref = $bindable(null),
		class: className,
		userId,
		name,
		size,
		...restProps
	}: Props = $props();
</script>

<span
	bind:this={ref}
	data-slot="user-avatar"
	title={name}
	class={cn(userAvatarVariants({ size }), avatarTone(userId), className)}
	{...restProps}
>
	{initials(name)}
</span>
