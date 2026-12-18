<script lang="ts">
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import PanelLeftOpenIcon from '@lucide/svelte/icons/panel-left-open';
	import ListIcon from '@lucide/svelte/icons/list';
	import { untrack } from 'svelte';
	import { refreshAll } from '$app/navigation';
	import type { PageResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import DocPageView from '#lib/features/docs/DocPageView.svelte';
	import PagesPanel from '#lib/features/docs/PagesPanel.svelte';
	import PresenceStack from '#lib/features/docs/PresenceStack.svelte';
	import type { PresentPerson } from '#lib/features/docs/presence.js';
	import {
		docHref,
		docsHref,
		folderDocsHref,
		projectDocsHref
	} from '#lib/features/docs/doc-links.js';
	import type { SaveStatus } from '#lib/features/docs/page-saver.svelte.js';
	import { PageTree } from '#lib/features/docs/page-tree.svelte.js';
	import SharePopover from '#lib/features/sharing/SharePopover.svelte';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// A doc the ClickUp way: its pages on the left, the open page on the right, saved as you type.
	let { data }: PageProps = $props();

	const app = getAppProvider();
	let tree = $state(
		new PageTree(
			app,
			untrack(() => data.doc.id),
			untrack(() => data.pages)
		)
	);
	let treeDoc = untrack(() => data.doc.id);

	// Another doc opened in the same view: a new tree. The same doc keeps its open folders.
	$effect(() => {
		const docId = data.doc.id;

		if (docId === treeDoc) return;
		treeDoc = docId;
		tree = new PageTree(
			app,
			docId,
			untrack(() => data.pages)
		);
	});
	let status = $state<SaveStatus>('saved');
	let present = $state<readonly PresentPerson[]>([]);
	/** Bumped by Reload: the page view mounts again on the fresh data. */
	let reloads = $state(0);

	async function reload(): Promise<void> {
		await refreshAll();
		reloads += 1;
	}
	/** The pages column can be closed, leaving the app sidebar and the page. */
	let pagesOpen = $state(true);

	// Open the tree down to the open page.
	$effect(() => {
		const ancestors = data.ancestors;

		void untrack(() => tree.reveal(ancestors));
	});

	function saved(page: PageResponse): void {
		tree.renamed(page.id, page.title, page.version);
	}

	const STATUS: Record<SaveStatus, string> = {
		saved: 'Saved',
		unsaved: 'Unsaved changes',
		saving: 'Saving…',
		failed: 'Could not save',
		conflict: 'Changed elsewhere',
		offline: 'Offline · changes kept until you reconnect',
		read_only: 'Read only',
		connecting: 'Connecting…'
	};
</script>

<svelte:head>
	<title>{data.page?.title ?? data.doc.name} · {data.doc.name} — Lava Up</title>
</svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex min-h-12 shrink-0 items-center gap-3 border-b border-line2 px-5 py-2">
		{#if !pagesOpen}
			<Button
				variant="ghost"
				size="icon-sm"
				class="-ml-1 text-ink3 hover:text-ink"
				aria-label="Show pages"
				title="Show pages"
				onclick={() => (pagesOpen = true)}
			>
				<PanelLeftOpenIcon />
			</Button>
		{/if}
		<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
			<span
				class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
				aria-hidden="true"
			>
				{data.space.name.slice(0, 1).toUpperCase()}
			</span>
			<a href={docsHref(data.space.id)} class="truncate text-ink2 hover:text-ink">
				{data.space.name}
			</a>
			{#if data.folder !== null}
				<span class="text-ink3">/</span>
				<a
					href={folderDocsHref(data.space.id, data.folder.id)}
					class="flex items-center gap-1 truncate text-ink2 hover:text-ink"
				>
					<FolderIcon class="size-3.5" />{data.folder.name}
				</a>
			{/if}
			{#if data.list !== null}
				<span class="text-ink3">/</span>
				<a
					href={projectDocsHref(data.space.id, data.list.id)}
					class="flex items-center gap-1 truncate text-ink2 hover:text-ink"
				>
					<ListIcon class="size-3.5" />{data.list.name}
				</a>
				{#if data.sprint !== null}
					<span class="text-ink3">/</span>
					<a
						href={projectDocsHref(data.space.id, data.list.id, data.sprint.id)}
						class="flex items-center gap-1 truncate text-ink2 hover:text-ink"
					>
						<CircleDashedIcon class="size-3.5" />{data.sprint.name}
					</a>
				{/if}
			{/if}
			<span class="text-ink3">/</span>
			<FileTextIcon class="size-4 shrink-0 text-info" />
			<h1 class="truncate text-[14px] font-medium text-ink">{data.doc.name}</h1>
		</nav>
		<div class="ml-auto flex items-center gap-3">
			<PresenceStack people={present} />
			<span
				class={cn(
					'flex items-center gap-1.5 text-[12.5px]',
					status === 'failed' || status === 'conflict'
						? 'text-bad'
						: status === 'offline' || status === 'read_only'
							? 'text-warn'
							: 'text-ink3'
				)}
				role="status"
			>
				{#if status === 'offline'}<span class="size-1.5 rounded-full bg-warn"></span>{/if}
				{STATUS[status]}
			</span>
		</div>
		{#if status === 'conflict' || status === 'failed' || status === 'read_only'}
			<Button variant="secondary" size="sm" onclick={() => void reload()}>Reload</Button>
		{/if}
		{#if data.page !== null}
			<SharePopover
				resourceType="doc_page"
				resourceId={data.page.id}
				sharePath={`/share/page/${data.page.id}`}
				memberPath={docHref(data.space.id, data.doc.id, data.page.id)}
				noun="page and its subpages"
			/>
		{/if}
	</header>

	<div class="flex min-h-0 flex-1">
		{#if pagesOpen}
			<PagesPanel
				{tree}
				spaceId={data.space.id}
				doc={data.doc}
				openPageId={data.page?.id ?? null}
				onClose={() => (pagesOpen = false)}
			/>
		{/if}
		<div class="min-h-0 flex-1 overflow-y-auto bg-panel">
			{#if data.page === null}
				<div class="grid h-full place-items-center p-10 text-center">
					<div class="grid gap-2">
						<p class="text-[15px] font-medium text-ink">This doc has no pages yet.</p>
						<p class="text-[13px] text-ink3">Add one from “Add page” on the left.</p>
					</div>
				</div>
			{:else}
				{#key `${data.page.id}:${String(reloads)}`}
					<DocPageView
						page={data.page}
						lastEditor={data.lastEditor}
						contributors={data.contributors}
						onSaved={saved}
						onStatus={(next: SaveStatus) => (status = next)}
						onPresence={(people: readonly PresentPerson[]) => (present = people)}
					/>
				{/key}
			{/if}
		</div>
	</div>
</div>
