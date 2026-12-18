<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import type { GitHubIntegrationResponse, GitHubTestResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import SettingRow from '../SettingRow.svelte';
	import SettingsCard from '../SettingsCard.svelte';
	import { parseRepo, randomHex } from '../integrations';
	import CopyField from './CopyField.svelte';
	import IntegrationHeader from './IntegrationHeader.svelte';
	import SecretField from './SecretField.svelte';

	type Props = { github: GitHubIntegrationResponse; onSaved: () => Promise<void> };
	let { github, onSaved }: Props = $props();

	const api = getAppProvider().api;
	const repoOf = (value: GitHubIntegrationResponse) =>
		value.default_owner !== null ? `${value.default_owner}/${value.default_repo ?? ''}` : '';

	let token = $state('');
	let clearToken = $state(false);
	let secret = $state('');
	let clearSecret = $state(false);
	let repo = $state(untrack(() => repoOf(github)));
	let saving = $state(false);
	let testing = $state(false);
	let test = $state<GitHubTestResponse | null>(null);
	let fields = $state(0); // remounts the secret fields after a save

	const repoError = $derived(
		repo.trim() !== '' && parseRepo(repo) === null ? 'Use owner/repository, e.g. acme/web.' : null
	);
	const envRepo = $derived(github.default_repo_source === 'environment');
	const dirty = $derived(
		token !== '' ||
			secret !== '' ||
			clearToken ||
			clearSecret ||
			(!envRepo && repo.trim() !== repoOf(github))
	);
	const stored = $derived(
		github.token.source === 'workspace' ||
			github.webhook_secret.source === 'workspace' ||
			github.default_repo_source === 'workspace'
	);

	async function save(): Promise<void> {
		if (repoError !== null) return;
		const parsed = parseRepo(repo);

		saving = true;
		try {
			await api.settings.updateGithub({
				...(token === '' ? {} : { token }),
				...(secret === '' ? {} : { webhook_secret: secret }),
				clear_token: clearToken,
				clear_webhook_secret: clearSecret,
				default_owner: parsed?.owner ?? null,
				default_repo: parsed?.repo ?? null
			});
			await onSaved();
			[token, secret, clearToken, clearSecret, test] = ['', '', false, false, null];
			fields += 1;
			toast.success('GitHub settings saved');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save GitHub settings.'));
		} finally {
			saving = false;
		}
	}

	async function runTest(): Promise<void> {
		testing = true;
		try {
			test = await api.settings.testGithub();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not reach the server.'));
		} finally {
			testing = false;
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
			await api.settings.disconnectGithub();
			await onSaved();
			repo = repoOf(github);
			fields += 1;
			toast.success('GitHub disconnected');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not disconnect GitHub.'));
		}
	}
</script>

<SettingsCard>
	<div class="mb-5 flex flex-wrap items-start justify-between gap-3">
		<IntegrationHeader
			icon={GitBranchIcon}
			tone="bg-[#24292f]"
			name="GitHub"
			description="Create branches from tasks, and move tasks when commits and pull requests mention their key."
			connected={github.connected}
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
			hint="A fine-grained token with Contents: read and write on your repositories."
			for="github-token"
		>
			<SecretField
				id="github-token"
				secret={github.token}
				bind:value={token}
				bind:clear={clearToken}
				placeholder="github_pat_…"
			/>
		</SettingRow>
		<SettingRow
			label="Default repository"
			hint="Where branches go unless a space has its own."
			for="github-repo"
		>
			<Input
				id="github-repo"
				bind:value={repo}
				placeholder="owner/repository"
				disabled={envRepo}
				aria-invalid={repoError !== null}
				class="max-w-sm font-mono text-[12.5px]"
			/>
			{#if envRepo}
				<p class="mt-1.5 text-[12px] text-ink3">Set on the server (environment).</p>
			{:else if repoError !== null}
				<p class="mt-1.5 text-[12px] text-red-600 dark:text-red-400">{repoError}</p>
			{/if}
		</SettingRow>
		<SettingRow
			label="Webhook"
			hint="In the repository: Settings › Webhooks › Add webhook. Content type application/json; events: pushes and pull requests."
		>
			<div class="flex flex-col gap-3">
				<div class="flex flex-col gap-1.5">
					<span class="text-[12px] font-medium text-ink2">Payload URL</span>
					<CopyField value={github.webhook_url} label="webhook URL" class="max-w-md" />
				</div>
				<span class="-mb-1.5 text-[12px] font-medium text-ink2">Secret</span>
				<SecretField
					id="github-secret"
					secret={github.webhook_secret}
					bind:value={secret}
					bind:clear={clearSecret}
					placeholder="Webhook secret"
					generate={() => randomHex()}
					generatedNote="Paste this into the GitHub webhook's Secret field, then save here."
				/>
			</div>
		</SettingRow>
	{/key}

	{#snippet footer()}
		{#if test !== null}
			<span
				class={cn(
					'mr-auto flex items-center gap-1.5 text-[12.5px]',
					test.ok ? 'text-emerald-700 dark:text-emerald-400' : 'text-red-600 dark:text-red-400'
				)}
				role="status"
			>
				{#if test.ok}<CircleCheckIcon class="size-4" />{:else}<CircleXIcon class="size-4" />{/if}
				{test.message}
			</span>
		{/if}
		<Button variant="outline" disabled={testing || !github.connected || dirty} onclick={runTest}>
			{#if testing}<Spinner />{/if} Test connection
		</Button>
		<Button disabled={!dirty || saving || repoError !== null} onclick={save}>
			{#if saving}<Spinner />{/if} Save
		</Button>
	{/snippet}
</SettingsCard>
