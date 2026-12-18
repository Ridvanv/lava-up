<script lang="ts">
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import type { AiRunResponse, AiStatusResponse, DocumentLanguage } from '@lavaup/sdk/rest';
	import { onDestroy, untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import DeliveryScopeFields from './DeliveryScopeFields.svelte';
	import RunCard from './RunCard.svelte';
	import { scopeLabel } from './ai-options';
	import { DeliveryScope } from './delivery-scope.svelte.js';

	type Props = { status: AiStatusResponse; listId: string | null; onClose: () => void };
	let { status, listId, onClose }: Props = $props();
	const app = getAppProvider();
	const scope = new DeliveryScope(getShellState(), app);
	untrack(() => scope.start(listId));

	let title = $state('');
	let language = $state<DocumentLanguage>('nl');
	let instructions = $state('');
	let announce = $state(true);
	let starting = $state(false);
	let current = $state<AiRunResponse | null>(null);
	let recent = $state<AiRunResponse[]>([]);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const sprintNames = $derived(
		scope.sprints
			.filter((sprint) => scope.sprintIds.includes(sprint.id))
			.map((sprint) => sprint.name)
	);
	const placeholder = $derived(
		`${language === 'nl' ? 'Opleverdocument' : 'Delivery document'} ${scope.list?.name ?? ''} – ${scopeLabel(sprintNames, scope.backlog)}`
	);
	const running = $derived(current?.status === 'running');

	async function loadRecent(): Promise<void> {
		recent = await app.api.ai.runs().catch(() => recent);
	}
	void loadRecent();

	function follow(run: AiRunResponse): void {
		current = run;
		clearTimeout(timer);
		if (run.status !== 'running') {
			void loadRecent();
			if (run.status === 'succeeded')
				toast.success('Delivery document ready', { description: run.name });

			return;
		}
		timer = setTimeout(() => {
			app.api.ai.run(run.id).then(follow, () => follow(run));
		}, 2500);
	}
	onDestroy(() => clearTimeout(timer));

	async function generate(): Promise<void> {
		if (scope.listId === null) return;
		starting = true;
		try {
			const run = await app.api.ai.createDeliveryDocument({
				group_id: scope.listId,
				sprint_ids: scope.sprintIds,
				include_backlog: scope.backlog,
				status_ids: scope.statusIds,
				language,
				announce,
				...(title.trim() === '' ? {} : { title: title.trim() }),
				...(instructions.trim() === '' ? {} : { instructions: instructions.trim() })
			});

			follow(run);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not start the document.'));
		} finally {
			starting = false;
		}
	}
</script>

<div class="flex min-h-0 flex-1 flex-col">
	<div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-5 py-5">
		{#if current !== null}
			<RunCard run={current} onOpen={onClose} />
		{/if}
		<DeliveryScopeFields {scope} />

		<div class="flex flex-col gap-1.5">
			<label for="ai-title" class="text-[11.5px] font-medium text-ink3">Document name</label>
			<input
				id="ai-title"
				bind:value={title}
				maxlength={100}
				{placeholder}
				class="h-9 rounded-lg border border-line bg-app px-3 text-[13px] text-ink outline-none placeholder:text-ink3 focus:border-lava/60 focus:ring-2 focus:ring-lava/15"
			/>
		</div>

		<div class="flex items-center justify-between gap-4">
			<span class="text-[11.5px] font-medium text-ink3">Language</span>
			<div
				class="flex rounded-lg border border-line bg-app p-0.5"
				role="radiogroup"
				aria-label="Language"
			>
				{#each [['nl', 'Nederlands'], ['en', 'English']] as const as [code, name] (code)}
					<Button
						variant="ghost"
						size="sm"
						role="radio"
						aria-checked={language === code}
						class={cn(
							'h-7 rounded-md px-3 text-[12px] font-normal text-ink3',
							language === code && 'bg-panel text-ink shadow-sm'
						)}
						onclick={() => (language = code)}
					>
						{name}
					</Button>
				{/each}
			</div>
		</div>

		<div class="flex flex-col gap-1.5">
			<label for="ai-instructions" class="text-[11.5px] font-medium text-ink3">
				Instructions for the writer <span class="font-normal">(optional)</span>
			</label>
			<textarea
				id="ai-instructions"
				bind:value={instructions}
				maxlength={2000}
				rows={3}
				placeholder="E.g. the audience is the client's marketing team; add a section about the release date."
				class="resize-none rounded-lg border border-line bg-app px-3 py-2 text-[13px] text-ink outline-none placeholder:text-ink3 focus:border-lava/60 focus:ring-2 focus:ring-lava/15"
			></textarea>
		</div>

		<label
			class="flex cursor-pointer items-center justify-between gap-4 rounded-lg border border-line bg-app px-3 py-2.5"
		>
			<span class="flex flex-col">
				<span class="text-[13px] text-ink">Post in the space's channel</span>
				<span class="text-[11.5px] text-ink3">
					Mentions the document, the list and the sprints.
				</span>
			</span>
			<Switch bind:checked={announce} />
		</label>

		{#if recent.some((run) => run.id !== current?.id)}
			<div class="flex flex-col gap-2">
				<span class="text-[11.5px] font-medium text-ink3">Recent documents</span>
				{#each recent.filter((run) => run.id !== current?.id).slice(0, 5) as run (run.id)}
					<RunCard {run} compact onOpen={onClose} />
				{/each}
			</div>
		{/if}
	</div>

	<div class="flex items-center gap-3 border-t border-line2 px-5 py-3">
		<p class="min-w-0 flex-1 truncate text-[12px] text-ink3">
			Written by {status.model ?? 'the AI'} from work notes in {scopeLabel(
				sprintNames,
				scope.backlog
			) || 'nothing yet'}
		</p>
		<Button disabled={!scope.ready || starting || running} onclick={() => void generate()}>
			{#if starting || running}<Spinner />{:else}<SparklesIcon />{/if}
			{running ? 'Writing…' : 'Generate'}
		</Button>
	</div>
</div>
