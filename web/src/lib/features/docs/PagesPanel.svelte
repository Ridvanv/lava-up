<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
	import PanelLeftCloseIcon from '@lucide/svelte/icons/panel-left-close';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import type { PageRowResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import { docHref } from './doc-links';
	import { MAX_PAGE_DEPTH, type PageTree } from './page-tree.svelte';

	// ClickUp's "Pages" column: the doc's pages as a tree (chevrons open subpages), "+" on a row adds a
	// subpage, "⋯" archives, and "Add page" at the end adds a top-level page.
	type Props = {
		tree: PageTree;
		spaceId: string;
		doc: { readonly id: string; readonly name: string };
		openPageId: string | null;
		/** Closes the column (the doc header shows a button to open it again). */
		onClose: () => void;
	};
	let { tree, spaceId, doc, openPageId, onClose }: Props = $props();

	async function add(parentId: string | null): Promise<void> {
		try {
			const page = await tree.create(parentId);

			await goto(docHref(spaceId, doc.id, page.id));
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not add the page.'));
		}
	}

	async function archive(page: PageRowResponse): Promise<void> {
		try {
			await tree.archive(page);
			toast.success(`“${page.title}” archived`);
			if (page.id === openPageId) {
				const next = tree.first();

				await goto(docHref(spaceId, doc.id, next?.id ?? null));
			}
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not archive the page.'));
		}
	}

	const row =
		'group/page flex h-8 items-center gap-1 rounded-md pr-1.5 text-[13.5px] text-ink2 hover:bg-hover hover:text-ink data-[open=true]:bg-hover data-[open=true]:font-medium data-[open=true]:text-ink';
	const rowTool =
		'size-6 rounded text-ink3 opacity-0 group-hover/page:opacity-100 hover:bg-line hover:text-ink focus-visible:opacity-100 data-[state=open]:opacity-100';
</script>

{#snippet pages(rows: readonly PageRowResponse[])}
	{#each rows as page (page.id)}
		<li>
			<div
				class={row}
				data-open={page.id === openPageId}
				style={`padding-left: ${String(4 + page.depth * 14)}px`}
			>
				{#if page.child_count > 0}
					<Button
						variant="ghost"
						size="icon-xs"
						class="size-5 shrink-0 text-ink3 hover:bg-line"
						aria-label={`${tree.isExpanded(page.id) ? 'Close' : 'Open'} ${page.title}`}
						aria-expanded={tree.isExpanded(page.id)}
						onclick={() => void tree.toggle(page)}
					>
						<ChevronRightIcon
							class={cn('size-3.5 transition-transform', tree.isExpanded(page.id) && 'rotate-90')}
						/>
					</Button>
				{:else}
					<span class="size-5 shrink-0"></span>
				{/if}
				<a
					href={docHref(spaceId, doc.id, page.id)}
					class="flex min-w-0 flex-1 items-center gap-2"
					aria-current={page.id === openPageId ? 'page' : undefined}
				>
					<FileTextIcon class="size-4 shrink-0 text-ink3" />
					<span class="truncate">{page.title}</span>
				</a>
				{#if page.depth < MAX_PAGE_DEPTH}
					<Button
						variant="ghost"
						size="icon-xs"
						class={rowTool}
						aria-label={`Add a page in ${page.title}`}
						onclick={() => void add(page.id)}
					>
						<PlusIcon />
					</Button>
				{/if}
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class={cn(rowTool, 'flex items-center justify-center')}>
						<MoreHorizontalIcon class="size-4" />
						<span class="sr-only">More for {page.title}</span>
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="start" class="w-44">
						{#if page.depth < MAX_PAGE_DEPTH}
							<DropdownMenu.Item onSelect={() => void add(page.id)}>
								<PlusIcon class="size-4" /> Add subpage
							</DropdownMenu.Item>
						{/if}
						<DropdownMenu.Item variant="destructive" onSelect={() => void archive(page)}>
							Archive page
						</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
			{#if tree.isExpanded(page.id) && tree.childrenOf(page.id).length > 0}
				<ul>{@render pages(tree.childrenOf(page.id))}</ul>
			{/if}
		</li>
	{/each}
{/snippet}

<aside
	class="flex w-72 shrink-0 flex-col border-r border-line2 bg-panel"
	aria-label={`Pages of ${doc.name}`}
>
	<div class="flex items-center gap-2 border-b border-line2 py-2.5 pr-2.5 pl-4">
		<h2 class="min-w-0 flex-1 truncate text-[14px] font-semibold text-ink" title={doc.name}>
			{doc.name}
		</h2>
		<Button
			variant="ghost"
			size="icon-sm"
			class="shrink-0 text-ink3 hover:text-ink"
			aria-label="Hide pages"
			title="Hide pages"
			onclick={onClose}
		>
			<PanelLeftCloseIcon />
		</Button>
	</div>
	<nav class="min-h-0 flex-1 overflow-y-auto py-3 pr-3 pl-2" aria-label="Pages">
		<h3 class="px-2 pb-1.5 text-[12px] font-medium text-ink3">Pages</h3>
		<ul class="grid gap-px">{@render pages(tree.top)}</ul>
		<Button
			variant="ghost"
			class="mt-1 h-8 w-full justify-start gap-2 px-2 text-[13.5px] font-normal text-ink3 hover:text-ink"
			onclick={() => void add(null)}
		>
			<PlusIcon class="size-4" /> Add page
		</Button>
	</nav>
</aside>
