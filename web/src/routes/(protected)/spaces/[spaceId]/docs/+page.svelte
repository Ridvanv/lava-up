<script lang="ts">
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListIcon from '@lucide/svelte/icons/list';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import type { DocResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import DocSection from '#lib/features/docs/DocSection.svelte';
	import { projectDocsHref } from '#lib/features/docs/doc-links.js';
	import {
		type HubFilter,
		type HubSection,
		inSection,
		spaceSections,
		visibleSections
	} from '#lib/features/docs/docs-hub.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import type { PageProps } from './$types';

	// A space's Docs page (ClickUp's Docs): the space's own docs and each folder's, with search and a
	// filter (`?folder=`). Each project (list) has its own Docs page with its sprints' docs; its card here
	// leads there.
	let { data }: PageProps = $props();

	const app = getAppProvider();
	const shell = getShellState();
	let query = $state('');
	let place = $state<HubFilter>(page.url.searchParams.get('folder') ?? 'all');
	const searching = $derived(query.trim() !== '');
	const allSections = $derived(spaceSections(data.space.name, data.folders));
	const sections = $derived(
		visibleSections(allSections, place).map((section) => ({
			...section,
			docs: data.docs.filter(
				(doc) =>
					inSection(doc, section) && doc.name.toLowerCase().includes(query.trim().toLowerCase())
			)
		}))
	);
	const projectCount = (listId: string) =>
		data.docs.filter((doc) => doc.group_id === listId).length;
	const location = (doc: DocResponse) =>
		doc.folder_id === null
			? data.space.name
			: (data.folders.find((folder) => folder.id === doc.folder_id)?.name ?? 'Folder');

	function newDoc(section: HubSection | null): void {
		shell.newDoc = {
			spaceId: data.space.id,
			folderId: section?.kind === 'folder' ? section.id : null,
			listId: null,
			sprintId: null
		};
	}

	async function archive(doc: DocResponse): Promise<void> {
		try {
			await app.api.docs.archiveDocsArchive(doc.id);
			toast.success(`“${doc.name}” archived`);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not archive the doc.'));
		}
	}

	const chip =
		'flex h-7 items-center gap-1.5 rounded-md px-2.5 text-[12.5px] text-ink2 hover:bg-hover hover:text-ink aria-pressed:bg-lava/15 aria-pressed:font-medium aria-pressed:text-lava2';
</script>

<svelte:head><title>{data.space.name} · Docs — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex min-h-12 shrink-0 items-center gap-3 border-b border-line2 px-6 py-2">
		<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[14px]">
			<span
				class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
				aria-hidden="true"
			>
				{data.space.name.slice(0, 1).toUpperCase()}
			</span>
			<span class="truncate text-ink2">{data.space.name}</span>
			<span class="text-ink3">/</span>
			<FileTextIcon class="size-4 text-ink2" />
			<h1 class="text-[15px] font-semibold text-ink">Docs</h1>
		</nav>
		<Button
			size="sm"
			class="ml-auto"
			onclick={() =>
				newDoc(place === 'all' ? null : (allSections.find((item) => item.id === place) ?? null))}
		>
			<PlusIcon /> New doc
		</Button>
	</header>

	<div class="flex shrink-0 flex-wrap items-center gap-1 border-b border-line2 px-6 py-2">
		<Button
			variant="ghost"
			class={chip}
			aria-pressed={place === 'all'}
			onclick={() => (place = 'all')}
		>
			All
		</Button>
		<Button
			variant="ghost"
			class={chip}
			aria-pressed={place === 'space'}
			onclick={() => (place = 'space')}
		>
			<LayersIcon class="size-3.5" /> Space
		</Button>
		{#each data.folders as folder (folder.id)}
			<Button
				variant="ghost"
				class={chip}
				aria-pressed={place === folder.id}
				onclick={() => (place = folder.id)}
			>
				<FolderIcon class="size-3.5" />
				{folder.name}
			</Button>
		{/each}
		<label
			class="ml-auto flex h-7 w-56 items-center gap-2 rounded-md border border-line bg-app px-2.5 text-ink3"
		>
			<SearchIcon class="size-3.5" />
			<span class="sr-only">Search docs</span>
			<input
				bind:value={query}
				placeholder="Search docs"
				class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
			/>
		</label>
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto px-6 py-4 pb-24">
		<div class="grid gap-6">
			{#each sections as section (section.id ?? 'space')}
				{#if !searching || section.docs.length > 0}
					<DocSection
						kind={section.kind}
						name={section.name}
						docs={section.docs}
						spaceId={data.space.id}
						{searching}
						{location}
						onNew={() => newDoc(section)}
						onArchive={(doc: DocResponse) => void archive(doc)}
					/>
				{/if}
			{/each}

			{#if data.lists.length > 0 && !searching}
				<section class="grid gap-2" aria-label="Project docs">
					<h2 class="flex items-center gap-2 text-[13px] font-medium text-ink2">
						Project docs
						<span class="font-normal text-ink3">Each project's docs and its sprints' docs</span>
					</h2>
					<div class="grid grid-cols-[repeat(auto-fill,minmax(15rem,1fr))] gap-2">
						{#each data.lists as list (list.id)}
							<a
								href={projectDocsHref(data.space.id, list.id)}
								class="grid gap-1 rounded-xl border border-line bg-panel px-4 py-3 hover:border-lava/50 hover:bg-hover/40"
							>
								<span class="flex min-w-0 items-center gap-2 text-[13.5px] font-medium text-ink">
									<ListIcon class="size-4 shrink-0 text-ink2" />
									<span class="truncate">{list.name}</span>
								</span>
								<span class="flex items-center gap-1.5 text-[12px] text-ink3">
									{#if list.folder !== null}<FolderIcon class="size-3" />{list.folder} ·{/if}
									<span class="tnum">{projectCount(list.id)}</span>
									{projectCount(list.id) === 1 ? 'doc' : 'docs'} ·
									<span class="tnum">{list.sprints}</span>
									{list.sprints === 1 ? 'sprint' : 'sprints'}
								</span>
							</a>
						{/each}
					</div>
				</section>
			{/if}
		</div>
	</div>
</div>
