<script lang="ts">
	import type { StatusResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { chipClass } from './chip';

	// The list's statuses as pickable chips, each with its colour dot; optionally "Any status".
	type Props = {
		statuses: readonly StatusResponse[];
		selected: string | null;
		any?: boolean;
		onPick: (id: string | null) => void;
	};
	let { statuses, selected, any = false, onPick }: Props = $props();
</script>

<div class="flex flex-wrap gap-1.5" role="group" aria-label="Status">
	{#if any}
		<Button
			variant="ghost"
			aria-pressed={selected === null}
			class={chipClass(selected === null)}
			onclick={() => onPick(null)}
		>
			Any status
		</Button>
	{/if}
	{#each statuses as status (status.id)}
		<Button
			variant="ghost"
			aria-pressed={selected === status.id}
			class={chipClass(selected === status.id)}
			onclick={() => onPick(status.id)}
		>
			<span class="size-2 rounded-full" style={`background: ${status.color}`}></span>
			{status.name}
		</Button>
	{/each}
</div>
