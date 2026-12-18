<script lang="ts">
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleXIcon from '@lucide/svelte/icons/circle-x';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import MessageSquareIcon from '@lucide/svelte/icons/message-square';
	import type { AiRunResponse } from '@lavaup/sdk/rest';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { mentionHref } from '#lib/features/chat/mention-href.js';
	import { cn } from '#lib/utils.js';
	import { elapsed, providerInfo } from './ai-options';

	type Props = { run: AiRunResponse; compact?: boolean; onOpen?: () => void };
	let { run, compact = false, onOpen }: Props = $props();

	let now = $state(Date.now());
	$effect(() => {
		if (run.status !== 'running') return;
		const timer = setInterval(() => (now = Date.now()), 1000);

		return () => clearInterval(timer);
	});
	const seconds = $derived(
		Math.max(
			0,
			Math.round(
				((run.finished_at === null ? now : Date.parse(run.finished_at)) -
					Date.parse(run.created_at)) /
					1000
			)
		)
	);
	const docHref = $derived(
		run.doc_id === null
			? null
			: mentionHref({ kind: 'doc', ref: run.doc_id, workspace_id: run.workspace_id })
	);
	const provider = $derived(
		providerInfo(
			run.provider === 'anthropic' || run.provider === 'openai' || run.provider === 'groq'
				? run.provider
				: null
		)
	);
</script>

<div
	class={cn(
		'rounded-xl border border-line bg-app',
		compact ? 'px-3 py-2.5' : 'p-4',
		run.status === 'running' && !compact && 'border-lava/40 bg-lava/[0.04]'
	)}
>
	<div class="flex items-start gap-3">
		<span
			class={cn(
				'mt-0.5 grid size-7 shrink-0 place-items-center rounded-lg',
				run.status === 'succeeded'
					? 'bg-emerald-500/10 text-emerald-600'
					: run.status === 'failed'
						? 'bg-red-500/10 text-red-600'
						: 'bg-lava/10 text-lava'
			)}
		>
			{#if run.status === 'running'}<Spinner
					class="size-3.5"
				/>{:else if run.status === 'succeeded'}<CircleCheckIcon class="size-4" />{:else}<CircleXIcon
					class="size-4"
				/>{/if}
		</span>
		<div class="min-w-0 flex-1">
			<p class="truncate text-[13px] font-medium text-ink">{run.name}</p>
			<p class="truncate text-[11.5px] text-ink3">
				{run.list_name} · {run.scope} · {run.task_count} tasks · {run.status === 'running'
					? 'writing'
					: 'took'}
				{elapsed(seconds)}
			</p>
		</div>
		{#if compact && docHref !== null}
			<Button variant="ghost" size="sm" href={docHref} onclick={onOpen}>Open</Button>
		{/if}
	</div>
	{#if !compact}
		{#if run.status === 'running'}
			<div class="mt-3 h-1 overflow-hidden rounded-full bg-line2">
				<div
					class="h-full w-1/3 animate-[ai-progress_1.6s_ease-in-out_infinite] rounded-full bg-lava"
				></div>
			</div>
			<p class="mt-2 text-[12px] text-ink3">
				{provider?.name ?? run.provider} ({run.model}) is reading the work notes and writing the
				document. You can close this sheet: it is saved as a doc and posted in the space's channel
				when ready.
			</p>
		{:else if run.status === 'failed'}
			<p class="mt-2 text-[12.5px] text-red-600">{run.error ?? 'Failed.'}</p>
		{:else}
			<div class="mt-3 flex flex-wrap items-center gap-2">
				{#if docHref !== null}
					<Button size="sm" href={docHref} onclick={onOpen}><FileTextIcon /> Open document</Button>
				{/if}
				{#if run.announced}
					<Button variant="outline" size="sm" href={resolve('/(protected)/chat')} onclick={onOpen}>
						<MessageSquareIcon /> Posted in the space's channel
					</Button>
				{/if}
			</div>
		{/if}
	{/if}
</div>

<style>
	@keyframes -global-ai-progress {
		0% {
			transform: translateX(-100%);
		}
		100% {
			transform: translateX(300%);
		}
	}
</style>
