<script lang="ts">
	import type { Feature, FeatureState } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingsCard from '../SettingsCard.svelte';
	import { FEATURES, isEnabled, toggled } from './space-settings';

	type Props = { id: string; features: readonly FeatureState[] };
	let { id, features }: Props = $props();

	const api = getAppProvider().api;
	let current = $state<FeatureState[]>(untrack(() => [...features]));
	let busy = $state<Feature | null>(null);

	$effect(() => {
		const next = features;

		untrack(() => (current = [...next]));
	});

	async function set(feature: Feature, enabled: boolean): Promise<void> {
		const before = current;

		current = toggled(current, feature, enabled);
		busy = feature;
		try {
			current = await api.workspaces.putFeatures(id, { features: current });
		} catch (error) {
			current = before;
			toast.error(describeApiError(error, 'Could not change the feature.'));
		} finally {
			busy = null;
		}
	}
</script>

<SettingsCard title="Features" description="ClickApps: switch on only what this space uses.">
	<ul class="grid gap-x-6 sm:grid-cols-2">
		{#each FEATURES as item (item.feature)}
			<li
				class="flex items-start justify-between gap-4 border-b border-line2 py-3 sm:[&:nth-last-child(-n+2)]:border-b-0"
			>
				<label for="feature-{item.feature}" class="flex min-w-0 flex-col gap-0.5">
					<span class="text-[13px] font-medium text-ink">{item.label}</span>
					<span class="text-[12px] text-ink3">{item.hint}</span>
				</label>
				<Switch
					id="feature-{item.feature}"
					checked={isEnabled(current, item.feature)}
					disabled={busy !== null}
					onCheckedChange={(value: boolean) => set(item.feature, value)}
				/>
			</li>
		{/each}
	</ul>
</SettingsCard>
