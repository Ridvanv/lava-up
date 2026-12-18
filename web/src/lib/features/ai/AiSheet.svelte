<script lang="ts">
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import PlugIcon from '@lucide/svelte/icons/plug';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import type { AiSettingsResponse, AiStatusResponse } from '@lavaup/sdk/rest';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import DeliveryForm from './DeliveryForm.svelte';
	import ProviderMark from './ProviderMark.svelte';
	import ProviderSettings from './ProviderSettings.svelte';
	import { providerInfo } from './ai-options';

	let { open = $bindable(false) }: { open?: boolean } = $props();
	const api = getAppProvider().api;
	const admin = $derived(getUserProvider().can('users.manage'));

	let tab = $state('delivery');
	let status = $state<AiStatusResponse | null>(null);
	let settings = $state<AiSettingsResponse | null>(null);
	const provider = $derived(providerInfo(status?.provider));
	const listId = $derived(page.params.listId ?? null);

	async function refresh(): Promise<void> {
		[status, settings] = await Promise.all([
			api.ai.status(),
			admin ? api.ai.settings() : Promise.resolve(null)
		]);
		if (!status.configured && admin) tab = 'provider';
	}

	$effect(() => {
		if (open) void refresh();
	});
</script>

<Sheet.Root bind:open>
	<Sheet.Content
		side="right"
		class="flex w-[min(560px,100vw)] flex-col gap-0 border-line bg-panel p-0 data-[side=right]:w-[min(560px,100vw)] data-[side=right]:sm:max-w-[560px]"
	>
		<Tabs.Root bind:value={tab} class="flex min-h-0 flex-1 flex-col gap-0">
			<Sheet.Header class="gap-3 px-5 pt-4 pb-0">
				<div class="flex items-center gap-3">
					<span
						class="grid size-9 place-items-center rounded-xl bg-gradient-to-br from-lava to-lava2 text-white shadow-sm"
					>
						<SparklesIcon class="size-4.5" />
					</span>
					<div class="min-w-0 flex-1">
						<Sheet.Title class="text-[16px]">AI</Sheet.Title>
						<Sheet.Description class="text-[12.5px]">
							Documents written from the work in your spaces.
						</Sheet.Description>
					</div>
					{#if status?.configured && status.provider !== null}
						<span
							class="mr-6 flex items-center gap-1.5 rounded-full border border-line bg-app py-0.5 pr-2.5 pl-0.5 text-[11.5px] text-ink2"
						>
							<ProviderMark provider={status.provider} class="size-5 rounded-full text-[10px]" />
							{provider?.name} · <span class="font-mono">{status.model}</span>
						</span>
					{/if}
				</div>
				<Tabs.List class="w-full">
					<Tabs.Trigger value="delivery">
						<FileTextIcon class="size-3.5" />Delivery document
					</Tabs.Trigger>
					{#if admin}
						<Tabs.Trigger value="provider"><PlugIcon class="size-3.5" />Provider</Tabs.Trigger>
					{/if}
				</Tabs.List>
			</Sheet.Header>

			{#if status === null}
				<div class="flex flex-col gap-3 p-5">
					<Skeleton class="h-9 w-full" /><Skeleton class="h-40 w-full" /><Skeleton
						class="h-9 w-2/3"
					/>
				</div>
			{:else}
				<Tabs.Content value="delivery" class="flex min-h-0 flex-1 flex-col">
					{#if status.configured}
						<DeliveryForm {status} {listId} onClose={() => (open = false)} />
					{:else}
						<div class="flex flex-1 flex-col items-center justify-center gap-3 px-10 text-center">
							<span class="grid size-12 place-items-center rounded-2xl bg-lava/10 text-lava">
								<PlugIcon class="size-5" />
							</span>
							<p class="text-[14px] font-medium text-ink">No AI provider connected yet</p>
							<p class="text-[12.5px] text-ink3">
								{admin
									? 'Pick Claude, OpenAI or Groq, add an API key and choose a model.'
									: 'Ask an admin to connect Claude, OpenAI or Groq.'}
							</p>
							{#if admin}
								<Button size="sm" onclick={() => (tab = 'provider')}>Connect a provider</Button>
							{/if}
						</div>
					{/if}
				</Tabs.Content>
				{#if settings !== null}
					<Tabs.Content value="provider" class="min-h-0 flex-1 overflow-y-auto px-5 py-5">
						<ProviderSettings saved={settings} onSaved={refresh} />
					</Tabs.Content>
				{/if}
			{/if}
		</Tabs.Root>
	</Sheet.Content>
</Sheet.Root>
