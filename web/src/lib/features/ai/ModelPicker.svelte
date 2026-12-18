<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { cn } from '#lib/utils.js';
	import { filterModels } from './ai-options';

	type Props = {
		/** The chosen model; required, there is no default. */
		value: string;
		models: readonly string[];
		loading: boolean;
		/** Why the list could not be loaded. */
		error: string | null;
		/** Loading needs an API key. */
		canLoad: boolean;
		onLoad: () => void;
	};
	let { value = $bindable(), models, loading, error, canLoad, onLoad }: Props = $props();

	let query = $state('');
	const shown = $derived(filterModels(models, query));
</script>

<div class="flex flex-col gap-2">
	<div class="flex items-center gap-2">
		<input
			id="ai-model"
			bind:value
			placeholder="Type a model id or load the list"
			autocomplete="off"
			spellcheck="false"
			class="h-9 min-w-0 flex-1 rounded-lg border border-line bg-app px-3 font-mono text-[13px] text-ink outline-none placeholder:font-sans placeholder:text-ink3 focus:border-lava/60 focus:ring-2 focus:ring-lava/15"
		/>
		<Button
			variant="outline"
			size="sm"
			class="h-9"
			disabled={loading || !canLoad}
			title={canLoad ? undefined : 'Enter an API key first'}
			onclick={onLoad}
		>
			{#if loading}<Spinner />{:else}<RefreshCwIcon />{/if}
			{models.length > 0 ? 'Reload' : 'Load models'}
		</Button>
	</div>
	{#if error !== null}
		<p class="text-[12px] text-red-500">{error}</p>
	{/if}
	{#if models.length > 0}
		<div class="overflow-hidden rounded-lg border border-line bg-app">
			<label class="flex h-8 items-center gap-2 border-b border-line2 px-2.5 text-ink3">
				<SearchIcon class="size-3.5" />
				<span class="sr-only">Search models</span>
				<input
					bind:value={query}
					placeholder="Search {models.length} models…"
					class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
				/>
			</label>
			<div class="max-h-44 overflow-y-auto p-1" role="listbox" aria-label="Models">
				{#each shown as model (model)}
					<Button
						variant="ghost"
						role="option"
						aria-selected={model === value}
						class={cn(
							'h-auto w-full justify-start gap-2 rounded-md px-2 py-1.5 font-mono text-[12.5px] font-normal text-ink2',
							model === value && 'bg-lava/10 text-ink'
						)}
						onclick={() => (value = model)}
					>
						<CheckIcon class={cn('size-3.5 text-lava', model !== value && 'invisible')} />
						<span class="truncate">{model}</span>
					</Button>
				{:else}
					<p class="px-2 py-3 text-center text-[12px] text-ink3">No model matches “{query}”.</p>
				{/each}
			</div>
		</div>
	{/if}
</div>
