<script lang="ts">
	import CloudUploadIcon from '@lucide/svelte/icons/cloud-upload';
	import type { OneDriveIntegrationResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingRow from '../SettingRow.svelte';
	import SettingsCard from '../SettingsCard.svelte';
	import { BACKUP_INTERVALS, intervalLabel, isBackupKey, randomBase64 } from '../integrations';
	import IntegrationHeader from './IntegrationHeader.svelte';
	import SecretField from './SecretField.svelte';

	type Props = { onedrive: OneDriveIntegrationResponse; onSaved: () => Promise<void> };
	let { onedrive, onSaved }: Props = $props();

	const api = getAppProvider().api;

	let token = $state('');
	let clearToken = $state(false);
	let key = $state('');
	let folder = $state(untrack(() => onedrive.folder ?? '/Backups/LavaUp'));
	let interval = $state(untrack(() => String(onedrive.interval_hours)));
	let saving = $state(false);
	let running = $state(false);
	let fields = $state(0);

	const keyError = $derived(
		key !== '' && !isBackupKey(key) ? 'Must be 32 bytes, base64 (openssl rand -base64 32).' : null
	);
	const folderError = $derived(
		folder.trim() !== '' && !folder.trim().startsWith('/')
			? 'Start with /, e.g. /Backups/LavaUp.'
			: null
	);
	const dirty = $derived(
		token !== '' ||
			key !== '' ||
			clearToken ||
			folder.trim() !== (onedrive.folder ?? '/Backups/LavaUp') ||
			Number(interval) !== onedrive.interval_hours
	);
	const stored = $derived(
		onedrive.access_token.source === 'workspace' || onedrive.encryption_key.source === 'workspace'
	);
	const intervals = $derived(
		BACKUP_INTERVALS.some((item) => item.hours === onedrive.interval_hours)
			? BACKUP_INTERVALS
			: [
					...BACKUP_INTERVALS,
					{ hours: onedrive.interval_hours, label: intervalLabel(onedrive.interval_hours) }
				]
	);

	async function save(): Promise<void> {
		if (keyError !== null || folderError !== null) return;
		saving = true;
		try {
			await api.settings.updateOnedrive({
				...(token === '' ? {} : { access_token: token }),
				...(key === '' ? {} : { encryption_key: key }),
				clear_access_token: clearToken,
				folder: folder.trim() === '' ? null : folder.trim(),
				interval_hours: Number(interval)
			});
			await onSaved();
			[token, key, clearToken] = ['', '', false];
			fields += 1;
			toast.success('Backup settings saved');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save backup settings.'));
		} finally {
			saving = false;
		}
	}

	async function backUpNow(): Promise<void> {
		running = true;
		try {
			await api.backup.trigger();
			toast.success('Backup started', { description: 'It shows below when it finishes.' });
			setTimeout(() => void onSaved(), 4000);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not start a backup.'));
		} finally {
			running = false;
		}
	}

	let confirmDisconnect = $state(false);

	async function disconnect(): Promise<void> {
		// A second click confirms: it removes the token saved here.
		if (!confirmDisconnect) {
			confirmDisconnect = true;
			setTimeout(() => (confirmDisconnect = false), 4000);

			return;
		}
		confirmDisconnect = false;
		try {
			await api.settings.disconnectOnedrive();
			await onSaved();
			fields += 1;
			toast.success('OneDrive disconnected');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not disconnect OneDrive.'));
		}
	}
</script>

<SettingsCard>
	<div class="mb-5 flex flex-wrap items-start justify-between gap-3">
		<IntegrationHeader
			icon={CloudUploadIcon}
			tone="bg-[#0364b8]"
			name="OneDrive backup"
			description="An encrypted copy of the whole database in your OneDrive, on a schedule or on demand."
			connected={onedrive.connected}
		/>
		{#if stored}
			<Button variant="ghost" size="sm" class="text-red-600" onclick={disconnect}>
				{confirmDisconnect ? 'Click again to disconnect' : 'Disconnect'}
			</Button>
		{/if}
	</div>

	{#key fields}
		<SettingRow
			label="Access token"
			hint="A Microsoft Graph token with Files.ReadWrite."
			for="onedrive-token"
		>
			<SecretField
				id="onedrive-token"
				secret={onedrive.access_token}
				bind:value={token}
				bind:clear={clearToken}
				placeholder="eyJ0eXAi…"
			/>
		</SettingRow>
		<SettingRow
			label="Encryption key"
			hint="Backups are encrypted with it before upload. Restores need this exact key."
			for="onedrive-key"
		>
			<SecretField
				id="onedrive-key"
				secret={onedrive.encryption_key}
				bind:value={key}
				removable={false}
				placeholder="32 bytes, base64"
				generate={() => randomBase64(32)}
				generatedNote="Copy this key to your password manager now. It is not shown again, and without it backups cannot be restored."
			/>
			{#if keyError !== null}
				<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">{keyError}</p>
			{/if}
		</SettingRow>
	{/key}
	<SettingRow label="Folder" hint="Created in OneDrive if it does not exist." for="onedrive-folder">
		<Input
			id="onedrive-folder"
			bind:value={folder}
			placeholder="/Backups/LavaUp"
			aria-invalid={folderError !== null}
			class="max-w-sm font-mono text-[12.5px]"
		/>
		{#if folderError !== null}
			<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">{folderError}</p>
		{/if}
	</SettingRow>
	<SettingRow label="Schedule">
		<Select.Root type="single" bind:value={interval}>
			<Select.Trigger class="h-9 w-full max-w-sm">{intervalLabel(Number(interval))}</Select.Trigger>
			<Select.Content>
				{#each intervals as option (option.hours)}
					<Select.Item value={String(option.hours)} label={option.label}>
						{option.label}
					</Select.Item>
				{/each}
			</Select.Content>
		</Select.Root>
	</SettingRow>

	{#snippet footer()}
		<Button
			variant="outline"
			disabled={running || !onedrive.connected || dirty}
			onclick={backUpNow}
		>
			{#if running}<Spinner />{/if} Back up now
		</Button>
		<Button disabled={!dirty || saving || keyError !== null || folderError !== null} onclick={save}>
			{#if saving}<Spinner />{/if} Save
		</Button>
	{/snippet}
</SettingsCard>
