<script lang="ts">
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';
	import type { Mentionable } from '../../../mention-text';

	// The people list that opens above the comment box while typing "@…". The box keeps focus and
	// drives it with ↑ ↓ Enter/Tab; clicking a name works too.
	type Props = {
		people: readonly Mentionable[];
		active: number;
		onPick: (person: Mentionable) => void;
	};
	let { people, active, onPick }: Props = $props();
</script>

<div
	class="absolute right-2 bottom-full left-2 z-20 mb-1 max-h-56 overflow-y-auto rounded-lg border border-line bg-card2 p-1 shadow-lg"
	role="listbox"
	aria-label="Mention someone"
>
	{#each people as person, index (person.user_id)}
		<Button
			variant="ghost"
			role="option"
			aria-selected={index === active}
			class={cn(
				'h-8 w-full justify-start gap-2 px-2 text-[13px] font-normal',
				index === active && 'bg-hover'
			)}
			onmousedown={(event: MouseEvent) => event.preventDefault()}
			onclick={() => onPick(person)}
		>
			<UserAvatar userId={person.user_id} name={person.display_name} />
			<span class="truncate">{person.display_name}</span>
		</Button>
	{:else}
		<p class="px-2 py-2 text-[12px] text-ink3">No one with that name in this list.</p>
	{/each}
</div>
