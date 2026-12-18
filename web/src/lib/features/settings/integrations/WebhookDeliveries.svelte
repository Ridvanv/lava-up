<script lang="ts">
	import WebhookIcon from '@lucide/svelte/icons/webhook';
	import type { WebhookDeliveryResponse } from '@lavaup/sdk/rest';
	import { cn } from '#lib/utils.js';
	import SettingsCard from '../SettingsCard.svelte';
	import { shortDateTime } from '../integrations';

	let { deliveries }: { deliveries: readonly WebhookDeliveryResponse[] } = $props();
</script>

<SettingsCard title="Recent webhook deliveries" description="The last events GitHub sent here.">
	{#if deliveries.length === 0}
		<div class="flex flex-col items-center gap-1.5 py-6 text-center">
			<WebhookIcon class="size-5 text-ink3" />
			<p class="text-[13px] text-ink2">Nothing received yet</p>
			<p class="text-[12px] text-ink3">Push a commit that mentions a task key, like WEB-12.</p>
		</div>
	{:else}
		<ul class="flex flex-col divide-y divide-line2">
			{#each deliveries as delivery (delivery.id)}
				{@const failed = delivery.error !== null}
				<li class="flex items-center gap-3 py-2.5 text-[12.5px] first:pt-0 last:pb-0">
					<span
						class={cn(
							'size-2 shrink-0 rounded-full',
							failed ? 'bg-red-500' : delivery.processed_at ? 'bg-emerald-500' : 'bg-amber-500'
						)}
					></span>
					<span class="w-28 shrink-0 font-mono text-ink">{delivery.event}</span>
					<span class="min-w-0 flex-1 truncate text-ink3" title={delivery.error ?? undefined}>
						{failed ? delivery.error : delivery.processed_at ? 'Processed' : 'Queued'}
					</span>
					<span class="shrink-0 text-ink3 tnum">{shortDateTime(delivery.received_at)}</span>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
