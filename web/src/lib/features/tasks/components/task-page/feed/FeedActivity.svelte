<script lang="ts">
	import type { ActivityResponse } from '@lavaup/sdk/rest';
	import { describeActivity, type ActivityLookup } from '../../../activity-text';

	// One history line (ClickUp): "Name changed status from ● To Do to ● Done", time on the right.
	type Props = { event: ActivityResponse; lookup: ActivityLookup };
	let { event, lookup }: Props = $props();

	const segments = $derived(describeActivity(event, lookup));
	const time = (iso: string) =>
		new Intl.DateTimeFormat('en-US', { hour: 'numeric', minute: '2-digit' }).format(new Date(iso));
</script>

<div class="flex items-baseline gap-3 text-[12.5px] leading-5 text-ink3">
	<p class="min-w-0 flex-1">
		{#if event.actor}<span class="mr-1 font-medium text-ink2">{event.actor.display_name}</span>{/if}
		{#each segments as segment, index (index)}
			{#if typeof segment === 'string'}
				{segment}
			{:else}
				<span class="inline-flex items-baseline gap-1 font-medium text-ink2">
					{#if segment.color !== null}
						<span class="inline-block size-2 rounded-[3px]" style={`background: ${segment.color}`}
						></span>
					{/if}
					{segment.label}
				</span>
			{/if}
		{/each}
	</p>
	<time class="shrink-0 tnum" datetime={event.occurred_at}>{time(event.occurred_at)}</time>
</div>
