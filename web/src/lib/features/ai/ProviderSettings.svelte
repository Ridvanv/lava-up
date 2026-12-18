<script lang="ts">
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import type { AiProvider, AiSettingsResponse, AiTestResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import SecretField from '#lib/features/settings/integrations/SecretField.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import ModelPicker from './ModelPicker.svelte';
	import ProviderPicker from './ProviderPicker.svelte';
	import TestResult from './TestResult.svelte';
	import { providerInfo } from './ai-options';

	type Props = { saved: AiSettingsResponse; onSaved: () => Promise<void> };
	let { saved, onSaved }: Props = $props();
	const api = getAppProvider().api;

	let provider = $state<AiProvider>(untrack(() => saved.provider ?? 'anthropic'));
	let model = $state(untrack(() => saved.model ?? ''));
	let apiKey = $state('');
	let clearKey = $state(false);
	let models = $state<string[]>([]);
	let loadingModels = $state(false);
	let modelsError = $state<string | null>(null);
	let busy = $state<'save' | 'test' | 'clear' | null>(null);
	let test = $state<AiTestResponse | null>(null);
	let fields = $state(0);

	const info = $derived(providerInfo(provider));
	const sameProvider = $derived(saved.provider === provider);
	const keySecret = $derived(
		sameProvider ? saved.api_key : { set: false, hint: null, source: null }
	);
	const hasKey = $derived(apiKey.trim() !== '' || (sameProvider && saved.api_key.set && !clearKey));
	const dirty = $derived(
		!sameProvider || model.trim() !== (saved.model ?? '') || apiKey !== '' || clearKey
	);

	function pick(next: AiProvider): void {
		if (next === provider) return;
		provider = next;
		[models, modelsError, test, apiKey, clearKey] = [[], null, null, '', false];
		model = next === saved.provider ? (saved.model ?? '') : '';
	}

	async function loadModels(): Promise<void> {
		loadingModels = true;
		modelsError = null;
		try {
			const key = apiKey.trim();

			models = (await api.ai.models({ provider, ...(key === '' ? {} : { api_key: key }) })).models;
		} catch (error) {
			modelsError = describeApiError(error, 'Could not load the models.');
		} finally {
			loadingModels = false;
		}
	}

	async function act(kind: 'save' | 'test' | 'clear'): Promise<void> {
		busy = kind;
		try {
			if (kind === 'test') {
				test = await api.ai.test();

				return;
			}
			if (kind === 'clear') {
				await api.ai.clearSettings();
				[model, provider] = ['', 'anthropic'];
			} else {
				const key = apiKey.trim();

				await api.ai.updateSettings({
					provider,
					model: model.trim() === '' ? null : model.trim(),
					clear_api_key: clearKey,
					...(key === '' ? {} : { api_key: key })
				});
			}
			[apiKey, clearKey, test] = ['', false, null];
			fields += 1;
			await onSaved();
			if (kind === 'clear') {
				toast.success('AI disconnected');
			} else if (model.trim() === '') {
				toast.success('API key saved', { description: 'Now pick a model from the list.' });
				void loadModels();
			} else {
				toast.success('AI settings saved');
			}
		} catch (error) {
			toast.error(describeApiError(error, 'Could not update the AI settings.'));
		} finally {
			busy = null;
		}
	}
</script>

<div class="flex flex-col gap-6">
	<ProviderPicker
		value={provider}
		connected={saved.configured ? saved.provider : null}
		onPick={pick}
	/>

	<section class="flex flex-col gap-2.5">
		<div class="flex items-center justify-between">
			<h3 class="text-[12px] font-semibold tracking-wide text-ink3 uppercase">API key</h3>
			{#if info !== null}
				<a
					href={info.keyUrl}
					target="_blank"
					rel="noreferrer"
					class="flex items-center gap-1 text-[12px] text-ink3 hover:text-lava"
				>
					Get an API key <ExternalLinkIcon class="size-3" />
				</a>
			{/if}
		</div>
		{#key `${provider}-${String(fields)}`}
			<SecretField
				id="ai-key"
				secret={keySecret}
				bind:value={apiKey}
				bind:clear={clearKey}
				placeholder={info?.keyPlaceholder ?? ''}
			/>
		{/key}
		<p class="text-[12px] text-ink3">
			Stored encrypted. Only the last four characters are ever shown again.
		</p>
	</section>

	<section class="flex flex-col gap-2.5">
		<label for="ai-model" class="text-[12px] font-semibold tracking-wide text-ink3 uppercase">
			Model
		</label>
		<ModelPicker
			bind:value={model}
			{models}
			loading={loadingModels}
			error={modelsError}
			canLoad={hasKey}
			onLoad={() => void loadModels()}
		/>
		{#if model.trim() === '' && sameProvider && saved.api_key.set}
			<p class="text-[12px] text-amber-600 dark:text-amber-400">
				Key saved. Choose a model and save to turn on AI features.
			</p>
		{:else}
			<p class="text-[12px] text-ink3">
				Every AI feature uses this model. There is no fallback model.
			</p>
		{/if}
	</section>

	{#if test !== null}<TestResult {test} />{/if}

	<div class="flex items-center gap-2 border-t border-line2 pt-4">
		{#if saved.provider !== null}
			<Button
				variant="ghost"
				size="sm"
				class="text-red-600 hover:text-red-600"
				disabled={busy !== null}
				onclick={() => void act('clear')}
			>
				{#if busy === 'clear'}<Spinner />{/if} Disconnect
			</Button>
		{/if}
		<div class="ml-auto flex gap-2">
			<Button
				variant="outline"
				size="sm"
				disabled={busy !== null || !saved.configured || dirty}
				onclick={() => void act('test')}
			>
				{#if busy === 'test'}<Spinner />{/if} Test connection
			</Button>
			<Button
				size="sm"
				disabled={busy !== null || !dirty || !hasKey}
				onclick={() => void act('save')}
			>
				{#if busy === 'save'}<Spinner />{/if} Save
			</Button>
		</div>
	</div>
</div>
