<script lang="ts">
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingRow from '../SettingRow.svelte';
	import SettingsCard from '../SettingsCard.svelte';
	import { parseScale, SCALE_PRESETS, timeZones } from './space-settings';

	type Props = {
		id: string;
		name: string;
		description: string | null;
		timeZone: string;
		points: readonly number[];
		/** False for the team space: it only plans and holds docs, so it has no story points. */
		showPoints?: boolean;
		onSaved: () => Promise<void>;
	};
	let { id, name, description, timeZone, points, showPoints = true, onSaved }: Props = $props();

	const api = getAppProvider().api;
	const zones = timeZones();

	let draftName = $state(untrack(() => name));
	let draftDescription = $state(untrack(() => description ?? ''));
	let draftZone = $state(untrack(() => timeZone));
	let draftScale = $state(untrack(() => points.join(', ')));
	let saving = $state(false);

	const scale = $derived(parseScale(draftScale));
	const zoneOk = $derived(zones.length === 0 || zones.includes(draftZone.trim()));
	const changes = $derived({
		details: draftName.trim() !== name || draftDescription.trim() !== (description ?? ''),
		zone: draftZone.trim() !== timeZone,
		scale: showPoints && 'values' in scale && scale.values.join(',') !== points.join(',')
	});
	const dirty = $derived(changes.details || changes.zone || changes.scale);
	const valid = $derived(draftName.trim() !== '' && zoneOk && (!showPoints || 'values' in scale));

	async function save(): Promise<void> {
		if (!valid || !dirty) return;
		saving = true;
		try {
			await Promise.all([
				changes.details
					? api.workspaces.updateWorkspaces(id, {
							name: draftName.trim(),
							description: draftDescription.trim() === '' ? null : draftDescription.trim()
						})
					: null,
				changes.zone
					? api.workspaces.setWorkspacesTimeZone(id, { time_zone: draftZone.trim() })
					: null,
				changes.scale && 'values' in scale
					? api.workspaces.setWorkspacesPointScale(id, { values: scale.values })
					: null
			]);
			await onSaved();
			toast.success('Space updated');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the space.'));
		} finally {
			saving = false;
		}
	}
</script>

<SettingsCard title="Details" description="How the space is named, counts days and estimates work.">
	<SettingRow label="Name" for="space-name">
		<Input id="space-name" bind:value={draftName} maxlength={80} class="max-w-sm" />
	</SettingRow>
	<SettingRow label="Description" hint="Shown on the space overview." for="space-description">
		<Textarea id="space-description" bind:value={draftDescription} rows={2} class="max-w-md" />
	</SettingRow>
	<SettingRow
		label="Time zone"
		hint="Days for time totals, due dates and reports are counted in it."
		for="space-zone"
	>
		<Input
			id="space-zone"
			bind:value={draftZone}
			list="space-zones"
			aria-invalid={!zoneOk}
			class="max-w-sm"
		/>
		<datalist id="space-zones">
			{#each zones as zone (zone)}<option value={zone}></option>{/each}
		</datalist>
		{#if !zoneOk}
			<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">
				Pick a time zone from the list.
			</p>
		{/if}
	</SettingRow>
	{#if showPoints}
		<SettingRow label="Story points" hint="The values estimates can take." for="space-points">
			<Input id="space-points" bind:value={draftScale} class="max-w-sm font-mono text-[12.5px]" />
			<div class="mt-2 flex flex-wrap gap-1.5">
				{#each SCALE_PRESETS as preset (preset.label)}
					<Button
						variant="outline"
						size="xs"
						class="text-[11.5px]"
						onclick={() => (draftScale = preset.values.join(', '))}
					>
						{preset.label}
					</Button>
				{/each}
			</div>
			{#if 'error' in scale}
				<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">{scale.error}</p>
			{/if}
		</SettingRow>
	{/if}

	{#snippet footer()}
		<Button disabled={!dirty || !valid || saving} onclick={save}>
			{#if saving}<Spinner />{/if} Save
		</Button>
	{/snippet}
</SettingsCard>
