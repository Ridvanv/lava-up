<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';
	import { getProfileAside, type ProfilePerson } from './profile-aside.svelte';

	// Wraps an avatar (or a name) so clicking it opens the person's profile aside.
	type Props = { person: ProfilePerson; children: Snippet; class?: string };
	let { person, children, class: className }: Props = $props();

	const aside = getProfileAside();
</script>

{#if aside === null}
	{@render children()}
{:else}
	<Button
		variant="ghost"
		class={cn(
			'h-auto min-w-0 cursor-pointer rounded-full p-0 font-normal outline-none hover:bg-transparent focus-visible:ring-2 focus-visible:ring-ring',
			className
		)}
		aria-label={`Open ${person.display_name}'s profile`}
		aria-haspopup="dialog"
		onclick={() => aside.show(person)}
	>
		{@render children()}
	</Button>
{/if}
