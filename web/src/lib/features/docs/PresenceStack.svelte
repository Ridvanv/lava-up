<script lang="ts">
	import { initials } from '#lib/components/layout/initials.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import type { PresentPerson } from './presence';

	// Who else has the page open (ClickUp's doc header): avatars ringed in each person's caret
	// colour, a green dot on those typing, up to four then +N.
	type Props = { people: readonly PresentPerson[]; max?: number };
	let { people, max = 4 }: Props = $props();

	const shown = $derived(people.slice(0, max));
	const hidden = $derived(people.slice(max));
</script>

{#if people.length > 0}
	<div class="flex items-center -space-x-1.5" role="group" aria-label="People on this page">
		{#each shown as person (person.userId)}
			<Tooltip.Root>
				<Tooltip.Trigger
					class="relative inline-flex size-7 shrink-0 cursor-default items-center justify-center rounded-full bg-panel text-[11px] font-semibold text-white ring-2 ring-panel select-none"
					aria-label={`${person.name}, ${person.editing ? 'editing' : 'viewing'}`}
				>
					<span
						class="flex size-full items-center justify-center rounded-full border-2"
						style={`border-color: ${person.color}; background: color-mix(in srgb, ${person.color} 70%, #1b1b22)`}
					>
						{initials(person.name)}
					</span>
					{#if person.editing}
						<span
							class="absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full bg-ok ring-2 ring-panel"
						></span>
					{/if}
				</Tooltip.Trigger>
				<Tooltip.Content side="bottom">
					<span class="font-medium">{person.name}</span>
					<span class="opacity-70">· {person.editing ? 'Editing' : 'Viewing'}</span>
				</Tooltip.Content>
			</Tooltip.Root>
		{/each}
		{#if hidden.length > 0}
			<Tooltip.Root>
				<Tooltip.Trigger
					class="inline-flex size-7 cursor-default items-center justify-center rounded-full bg-hover text-[10.5px] font-semibold text-ink2 tnum ring-2 ring-panel"
				>
					+{hidden.length}
				</Tooltip.Trigger>
				<Tooltip.Content side="bottom">
					{hidden.map((person) => person.name).join(', ')}
				</Tooltip.Content>
			</Tooltip.Root>
		{/if}
	</div>
{/if}
