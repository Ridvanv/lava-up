<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import LockIcon from '@lucide/svelte/icons/lock';
	import { toast } from 'svelte-sonner';
	import { untrack } from 'svelte';
	import type { PageProps } from './$types';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import SettingRow from '#lib/features/settings/SettingRow.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import WorkspaceTile from '#lib/features/settings/WorkspaceTile.svelte';
	import { isHexColor, WORKSPACE_COLORS } from '#lib/features/settings/settings-nav.js';
	import { getWorkspaceProfile } from '#lib/features/settings/workspace-profile.svelte.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();
	const profile = getWorkspaceProfile();
	const canEdit = $derived(user.can('users.manage'));

	let name = $state(untrack(() => profile.name));
	let color = $state(untrack(() => profile.color));
	let saving = $state(false);

	const trimmed = $derived(name.trim());
	const nameError = $derived(
		trimmed === ''
			? 'Give the workspace a name.'
			: trimmed.length > 80
				? 'At most 80 characters.'
				: null
	);
	const colorOk = $derived(isHexColor(color));
	const dirty = $derived(trimmed !== profile.name || color.toLowerCase() !== profile.color);

	async function save(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (!canEdit || nameError !== null || !colorOk || !dirty) return;
		saving = true;
		try {
			const saved = await api.settings.updateProfile({ name: trimmed, color });

			profile.set(saved);
			name = saved.name;
			color = saved.color;
			toast.success('Workspace updated');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the workspace.'));
		} finally {
			saving = false;
		}
	}

	function reset(): void {
		name = profile.name;
		color = profile.color;
	}
</script>

<SettingsPage
	title="General"
	description="Your workspace's name and colour, as everyone sees them in the switcher and emails."
>
	<form onsubmit={save} novalidate>
		<SettingsCard title="Workspace profile">
			{#snippet aside()}
				{#if !canEdit}
					<span class="flex items-center gap-1 text-[12px] text-ink3">
						<LockIcon class="size-3.5" /> Only admins can change this
					</span>
				{/if}
			{/snippet}

			<div class="mb-5 flex items-center gap-4 rounded-lg bg-card2/50 p-4">
				<WorkspaceTile
					name={trimmed === '' ? 'W' : trimmed}
					color={colorOk ? color : profile.color}
					size="lg"
				/>
				<div class="min-w-0">
					<p class="truncate text-[16px] font-semibold text-ink">
						{trimmed === '' ? 'Untitled' : trimmed}
					</p>
					<p class="text-[12.5px] text-ink3">
						{data.spaces.length} space{data.spaces.length === 1 ? '' : 's'}
					</p>
				</div>
			</div>

			<SettingRow label="Name" hint="Shown in the workspace switcher." for="workspace-name">
				<Input
					id="workspace-name"
					bind:value={name}
					maxlength={80}
					disabled={!canEdit}
					aria-invalid={nameError !== null}
					class="max-w-sm"
				/>
				{#if nameError !== null}
					<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">{nameError}</p>
				{/if}
			</SettingRow>

			<SettingRow label="Colour" hint="The workspace avatar's background.">
				<div class="flex flex-wrap items-center gap-2" role="radiogroup" aria-label="Colour">
					{#each WORKSPACE_COLORS as swatch (swatch)}
						{@const selected = swatch === color.toLowerCase()}
						<Button
							variant="ghost"
							size="icon"
							role="radio"
							aria-checked={selected}
							aria-label={swatch}
							disabled={!canEdit}
							onclick={() => (color = swatch)}
							class={cn(
								'size-7 rounded-full p-0 ring-offset-2 ring-offset-panel transition hover:scale-110',
								selected && 'ring-2 ring-ink/70'
							)}
							style="background-color: {swatch}"
						>
							{#if selected}<CheckIcon class="size-3.5 text-white" />{/if}
						</Button>
					{/each}
					<Input
						aria-label="Custom colour (hex)"
						bind:value={color}
						maxlength={7}
						disabled={!canEdit}
						aria-invalid={!colorOk}
						class="h-8 w-24 font-mono text-[12.5px]"
					/>
				</div>
				{#if !colorOk}
					<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">Use a #rrggbb colour.</p>
				{/if}
			</SettingRow>

			{#snippet footer()}
				{#if canEdit}
					<Button variant="ghost" type="button" disabled={!dirty || saving} onclick={reset}>
						Discard
					</Button>
					<Button type="submit" disabled={!dirty || saving || nameError !== null || !colorOk}>
						{#if saving}<Spinner />{/if} Save changes
					</Button>
				{:else}
					<span class="text-[12px] text-ink3">Ask an admin to rename the workspace.</span>
				{/if}
			{/snippet}
		</SettingsCard>
	</form>
</SettingsPage>
