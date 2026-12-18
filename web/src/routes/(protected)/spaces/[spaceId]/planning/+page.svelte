<script lang="ts">
	import PlanningView from '#lib/features/planning/components/PlanningView.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<svelte:head><title>Planning · {data.space.name}</title></svelte:head>

{#key data.planning.group_id}
	<PlanningView
		space={data.space}
		initial={data.planning}
		query={data.query}
		statuses={data.statuses}
		fields={data.fields}
		spaces={data.spaces}
	/>
{/key}
