<script lang="ts">
	import BellRingIcon from '@lucide/svelte/icons/bell-ring';
	import FileJsonIcon from '@lucide/svelte/icons/file-json';
	import KeyRoundIcon from '@lucide/svelte/icons/key-round';
	import type { PushIntegrationResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import SettingRow from '../SettingRow.svelte';
	import SettingsCard from '../SettingsCard.svelte';
	import { describeSecret } from '../integrations';
	import { accountProblem } from './fcm';
	import IntegrationHeader from './IntegrationHeader.svelte';

	type Props = { push: PushIntegrationResponse; onSaved: () => Promise<void> };
	let { push, onSaved }: Props = $props();

	const api = getAppProvider().api;

	let enabled = $state(untrack(() => push.enabled));
	let projectId = $state(
		untrack(() => (push.project_id_source === 'workspace' ? (push.project_id ?? '') : ''))
	);
	let account = $state('');
	let editingAccount = $state(false);
	let clearAccount = $state(false);
	let saving = $state(false);
	let testing = $state(false);
	let result = $state<{ ok: boolean; message: string } | null>(null);
	let confirmDisconnect = $state(false);
	let fileInput = $state<HTMLInputElement | null>(null);

	const storedProject = $derived(
		push.project_id_source === 'workspace' ? (push.project_id ?? '') : ''
	);
	const problem = $derived(accountProblem(account));
	const dirty = $derived(
		enabled !== push.enabled ||
			projectId.trim() !== storedProject ||
			account.trim() !== '' ||
			clearAccount
	);
	const stored = $derived(
		push.service_account.source === 'workspace' ||
			push.project_id_source === 'workspace' ||
			push.enabled_source === 'workspace'
	);

	async function readFile(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
		const file = event.currentTarget.files?.[0];

		event.currentTarget.value = '';
		if (file === undefined) return;
		account = await file.text();
		editingAccount = true;
	}

	async function save(): Promise<void> {
		if (problem !== null) return;
		saving = true;
		try {
			await api.settings.updateFcm({
				enabled,
				project_id: projectId.trim() === '' ? null : projectId.trim(),
				...(account.trim() === '' ? {} : { service_account_json: account.trim() }),
				clear_service_account: clearAccount
			});
			await onSaved();
			[account, editingAccount, clearAccount, result] = ['', false, false, null];
			toast.success('Push settings saved', { description: 'Push uses them right away.' });
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save push settings.'));
		} finally {
			saving = false;
		}
	}

	async function test(): Promise<void> {
		testing = true;
		try {
			result = await api.settings.testFcm();
		} catch (error) {
			result = { ok: false, message: describeApiError(error, 'Could not run the check.') };
		} finally {
			testing = false;
		}
	}

	async function disconnect(): Promise<void> {
		// A second click confirms: it removes everything saved here.
		if (!confirmDisconnect) {
			confirmDisconnect = true;
			setTimeout(() => (confirmDisconnect = false), 4000);

			return;
		}
		confirmDisconnect = false;
		try {
			await api.settings.disconnectFcm();
			await onSaved();
			[account, editingAccount, clearAccount, result] = ['', false, false, null];
			projectId = '';
			toast.success('Firebase disconnected');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not disconnect Firebase.'));
		}
	}

	$effect(() => {
		// After a save or disconnect, the form starts again from what the server has.
		const next = push;

		untrack(() => {
			enabled = next.enabled;
			projectId = next.project_id_source === 'workspace' ? (next.project_id ?? '') : '';
		});
	});
</script>

<SettingsCard>
	<div class="mb-5 flex flex-wrap items-start justify-between gap-3">
		<IntegrationHeader
			icon={BellRingIcon}
			tone="bg-[#f59e0b]"
			name="Firebase Cloud Messaging"
			description="Push notifications on the mobile and desktop apps for mentions, assignments and due dates."
			connected={push.configured}
		/>
		{#if stored}
			<Button variant="ghost" size="sm" class="text-red-600" onclick={disconnect}>
				{confirmDisconnect ? 'Click again to disconnect' : 'Disconnect'}
			</Button>
		{/if}
	</div>

	<SettingRow
		label="Send push notifications"
		hint="Off keeps devices registered but sends nothing."
		for="fcm-enabled"
	>
		<div class="flex h-9 items-center gap-2">
			<Switch id="fcm-enabled" bind:checked={enabled} />
			<span class="text-[12.5px] text-ink3">
				{enabled ? 'On' : 'Off'}{push.enabled_source === 'environment'
					? ' · from server environment'
					: ''}
			</span>
		</div>
	</SettingRow>

	<SettingRow
		label="Service account"
		hint="Firebase console → Project settings → Service accounts → Generate new private key."
		for="fcm-account"
	>
		{#if editingAccount}
			<div class="flex flex-col gap-2">
				<Textarea
					id="fcm-account"
					bind:value={account}
					rows={6}
					spellcheck={false}
					autocomplete="off"
					placeholder={'{ "type": "service_account", "project_id": "…", "private_key": "…", "client_email": "…" }'}
					aria-invalid={problem !== null}
					class="font-mono text-[11.5px]"
				/>
				{#if problem !== null}
					<p class="text-[12px] text-red-600 dark:text-red-400">{problem}</p>
				{/if}
				<div class="flex gap-1">
					<Button
						variant="ghost"
						size="sm"
						onclick={() => {
							account = '';
							editingAccount = false;
						}}
					>
						Cancel
					</Button>
					<Button variant="ghost" size="sm" onclick={() => fileInput?.click()}>
						<FileJsonIcon /> Load from file
					</Button>
				</div>
			</div>
		{:else}
			<div class="flex flex-wrap items-center gap-2">
				<span
					class={cn(
						'inline-flex h-9 max-w-full items-center gap-2 rounded-lg border border-dashed border-line px-3 text-[12.5px]',
						push.service_account.set && !clearAccount ? 'text-ink2' : 'text-ink3',
						clearAccount && 'line-through'
					)}
				>
					<KeyRoundIcon class="size-3.5 shrink-0" />
					<span class="truncate">
						{push.client_email ?? describeSecret(push.service_account)}
					</span>
				</span>
				<Button variant="outline" size="sm" onclick={() => fileInput?.click()}>
					<FileJsonIcon />
					{push.service_account.set ? 'Replace from file' : 'Upload JSON key'}
				</Button>
				<Button variant="ghost" size="sm" onclick={() => (editingAccount = true)}>Paste</Button>
				{#if push.service_account.source === 'workspace'}
					<Button variant="ghost" size="sm" onclick={() => (clearAccount = !clearAccount)}>
						{clearAccount ? 'Keep' : 'Remove'}
					</Button>
				{/if}
			</div>
		{/if}
		<input
			bind:this={fileInput}
			type="file"
			accept="application/json,.json"
			class="hidden"
			onchange={readFile}
		/>
	</SettingRow>

	<SettingRow
		label="Project ID"
		hint="Leave empty to use the project named in the service account."
		for="fcm-project"
	>
		<Input
			id="fcm-project"
			bind:value={projectId}
			placeholder={push.project_id ?? 'my-firebase-project'}
			class="max-w-sm font-mono text-[12.5px]"
		/>
		{#if push.project_id !== null && projectId.trim() === ''}
			<p class="mt-1.5 text-[12px] text-ink3">
				Using <span class="font-mono text-ink2">{push.project_id}</span>{push.project_id_source ===
				'environment'
					? ' from the server environment'
					: ''}.
			</p>
		{/if}
	</SettingRow>

	{#if result !== null}
		<Alert.Root variant={result.ok ? 'default' : 'destructive'} class="mt-2">
			<Alert.Description>{result.message}</Alert.Description>
		</Alert.Root>
	{/if}

	{#snippet footer()}
		<Button
			variant="outline"
			disabled={testing || dirty || !push.service_account.set}
			onclick={test}
		>
			{#if testing}<Spinner />{/if} Test connection
		</Button>
		<Button disabled={!dirty || saving || problem !== null} onclick={save}>
			{#if saving}<Spinner />{/if} Save
		</Button>
	{/snippet}
</SettingsCard>
