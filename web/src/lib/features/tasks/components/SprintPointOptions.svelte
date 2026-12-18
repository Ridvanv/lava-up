<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { SPRINT_POINTS, type SprintPointSelection } from '../sprint-points.js';

	/** `undefined` means a mixed or off-scale selection, so nothing is marked as checked. */
	let {
		selected,
		onSelect
	}: {
		selected?: SprintPointSelection;
		onSelect: (points: SprintPointSelection) => void;
	} = $props();
</script>

{#each SPRINT_POINTS as points (points)}
	<DropdownMenu.Item onSelect={() => onSelect(points)}>
		<HexagonIcon class="size-3.5 text-ink2" />{points}
		{#if selected === points}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
	</DropdownMenu.Item>
{/each}
<DropdownMenu.Separator />
<DropdownMenu.Item onSelect={() => onSelect(null)}>
	No points
	{#if selected === null}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
</DropdownMenu.Item>
