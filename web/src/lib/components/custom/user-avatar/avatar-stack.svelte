<script lang="ts">
	import UserRoundIcon from '@lucide/svelte/icons/user-round';
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';
	import UserAvatar from './user-avatar.svelte';
	import type { UserAvatarSize } from './user-avatar-variants';

	type Person = { readonly user_id: string; readonly display_name: string };
	type Props = WithElementRef<HTMLAttributes<HTMLSpanElement>> & {
		people: readonly Person[];
		max?: number;
		size?: UserAvatarSize;
	};
	let {
		ref = $bindable(null),
		class: className,
		people,
		max = 3,
		size,
		...restProps
	}: Props = $props();

	const shown = $derived(people.slice(0, max));
	const extra = $derived(people.length - shown.length);
</script>

<!-- Avatars overlap by 6 px and show +N after `max`. Empty = dashed "unassigned". -->
<span
	bind:this={ref}
	data-slot="avatar-stack"
	class={cn('inline-flex items-center -space-x-1.5', className)}
	{...restProps}
>
	{#each shown as person (person.user_id)}
		<UserAvatar userId={person.user_id} name={person.display_name} {size} />
	{:else}
		<span
			class="inline-flex size-5 items-center justify-center rounded-full border border-dashed border-ink3 text-ink3"
			title="Unassigned"
			aria-label="Unassigned"
		>
			<UserRoundIcon class="size-3" />
		</span>
	{/each}
	{#if extra > 0}
		<span
			class="inline-flex size-5 items-center justify-center rounded-full bg-hover text-[9px] font-semibold text-ink2 tnum ring-2 ring-panel"
		>
			+{extra}
		</span>
	{/if}
</span>
