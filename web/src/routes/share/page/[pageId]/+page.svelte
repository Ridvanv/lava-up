<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import { SvelteSet } from 'svelte/reactivity';
	import { page as route } from '$app/state';
	import { BrandMark } from '#lib/components/custom/brand-mark/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { SHARED_DOC_PROSE } from '#lib/features/docs/editor/doc-prose.js';
	import { markdownHtml } from '#lib/features/tasks/markdown-html.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// A shared doc page, read-only (ClickUp's public doc page): the page and its subpages on the left (only
	// when it has some), the open one on the right.
	let { data }: PageProps = $props();

	const pages = $derived(data.pages);
	/** The shared page's own depth: its subpages indent from it. */
	const rootDepth = $derived(pages[0]?.depth ?? 0);
	let picked = $state<string | null>(route.url.hash.slice(1) || null);
	const open = $derived(pages.find((item) => item.id === picked) ?? pages[0] ?? null);
	const collapsed = new SvelteSet<string>();
	const hasChildren = $derived(
		new Set(pages.flatMap((item) => (item.parent_page_id === null ? [] : [item.parent_page_id])))
	);
	const updated = new Intl.DateTimeFormat('en-US', {
		month: 'short',
		day: 'numeric',
		year: 'numeric'
	});

	// Pages come in tree order with their depth: a collapsed page hides everything deeper until the next
	// page at its depth or above.
	const visible = $derived.by(() => {
		let hideBelow = Number.POSITIVE_INFINITY;

		return pages.filter((item) => {
			if (item.depth > hideBelow) return false;
			hideBelow = collapsed.has(item.id) ? item.depth : Number.POSITIVE_INFINITY;

			return true;
		});
	});

	function toggle(id: string): void {
		if (collapsed.has(id)) collapsed.delete(id);
		else collapsed.add(id);
	}

	/** The open subpage goes in the hash, so a reload keeps it (the token stays in the query). */
	function choose(id: string): void {
		picked = id;
		window.location.hash = id;
	}
</script>

<svelte:head><title>{open?.title ?? data.doc.name} · {data.doc.name} — Lava Up</title></svelte:head>
<svelte:window onhashchange={() => (picked = window.location.hash.slice(1) || null)} />

<div class="flex h-dvh flex-col bg-app">
	<header class="flex h-12 shrink-0 items-center gap-3 border-b border-line2 px-5">
		<BrandMark size="sm" />
		<FileTextIcon class="size-4 text-info" />
		<span class="truncate text-[14px] font-medium text-ink">{data.doc.name}</span>
		<span class="ml-auto inline-flex items-center gap-1.5 text-[12px] text-ink3">
			<EyeIcon class="size-3.5" /> Shared with you · view only
		</span>
	</header>

	<div class="flex min-h-0 flex-1">
		{#if pages.length > 1}
			<nav
				aria-label="Pages"
				class="hidden w-64 shrink-0 overflow-y-auto border-r border-line2 p-2 md:block"
			>
				{#each visible as item (item.id)}
					<div
						class="flex items-center"
						style:padding-left={`${String((item.depth - rootDepth) * 14)}px`}
					>
						{#if hasChildren.has(item.id)}
							<Button
								variant="ghost"
								size="icon-xs"
								class="shrink-0 text-ink3"
								aria-label={collapsed.has(item.id)
									? `Expand ${item.title}`
									: `Collapse ${item.title}`}
								aria-expanded={!collapsed.has(item.id)}
								onclick={() => toggle(item.id)}
							>
								<ChevronRightIcon
									class={cn('transition-transform', !collapsed.has(item.id) && 'rotate-90')}
								/>
							</Button>
						{:else}
							<span class="size-6 shrink-0"></span>
						{/if}
						<Button
							variant="ghost"
							size="sm"
							class={cn(
								'h-7 min-w-0 flex-1 justify-start px-1.5 text-[13px] font-normal text-ink2',
								open?.id === item.id && 'bg-hover font-medium text-ink'
							)}
							aria-current={open?.id === item.id ? 'page' : undefined}
							onclick={() => choose(item.id)}
						>
							<FileTextIcon class="size-3.5 shrink-0 text-ink3" />
							<span class="truncate">{item.title === '' ? 'Untitled' : item.title}</span>
						</Button>
					</div>
				{/each}
			</nav>
		{/if}

		<main class="min-h-0 flex-1 overflow-y-auto bg-panel">
			{#if open === null}
				<p class="grid h-full place-items-center text-[14px] text-ink3">
					This doc has no pages yet.
				</p>
			{:else}
				<article class="mx-auto w-full max-w-[860px] px-10 pt-14 pb-32">
					<h1 class="text-[36px] leading-tight font-bold text-ink">
						{open.title === '' ? 'Untitled' : open.title}
					</h1>
					<p class="mt-2 mb-6 text-[13px] text-ink3">
						Last updated {updated.format(new Date(open.updated_at))}
					</p>
					<div class={SHARED_DOC_PROSE} use:markdownHtml={open.body}></div>
				</article>
			{/if}
		</main>
	</div>
</div>
