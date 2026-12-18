<script lang="ts">
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import ListIcon from '@lucide/svelte/icons/list';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import type { DocResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import DocSection from '#lib/features/docs/DocSection.svelte';
	import { docsHref } from '#lib/features/docs/doc-links.js';
	import { projectDocs } from '#lib/features/docs/docs-hub.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// A project's (list's) Docs page: the project's own docs, then a section per sprint (the active one
	// first) with its plans, notes and retros. `?sprint=` shows one sprint.
	let { data }: PageProps = $props();

	const app = getAppProvider();
	const shell = getShellState();
	let query = $state('');
	let sprintId = $state<string | null>(page.url.searchParams.get('sprint'));
	const STATUS = { active: 'In progress', planned: 'Planned', completed: 'Completed' } as const;
	const ORDER = { active: 0, planned: 1, completed: 2 } as const;
	const sprints = $derived(
		[...data.sprints].sort((left, right) => ORDER[left.status] - ORDER[right.status])
	);
	const onlySprint = $derived(sprints.find((sprint) => sprint.id === sprintId) ?? null);
	const searching = $derived(query.trim() !== '');
	const matches = (docs: readonly DocResponse[]) =>
		docs.filter((doc) => doc.name.toLowerCase().includes(query.trim().toLowerCase()));
	const own = $derived(matches(projectDocs(data.docs, data.list.id, null)));
	const sprintSections = $derived(
		(onlySprint === null ? sprints : [onlySprint]).map((sprint) => ({
			...sprint,
			docs: matches(projectDocs(data.docs, data.list.id, sprint.id))
		}))
	);
	const sprintName = (id: string | null) =>
		data.sprints.find((sprint) => sprint.id === id)?.name ?? 'Sprint';
	const location = (doc: DocResponse) =>
		doc.sprint_id === null ? data.list.name : `${data.list.name} › ${sprintName(doc.sprint_id)}`;

	function newDoc(inSprint: string | null): void {
		shell.newDoc = { spaceId: data.space.id, listId: data.list.id, sprintId: inSprint };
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

<svelte:head><title>{data.list.name} · Docs — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex min-h-12 shrink-0 items-center gap-3 border-b border-line2 px-6 py-2">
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
				<span class="truncate text-ink2">{data.folder.name}</span>
			{/if}
			<span class="text-ink3">/</span>
			<ListIcon class="size-4 text-ink2" />
			<span class="truncate text-ink2">{data.list.name}</span>
			<span class="text-ink3">/</span>
			<FileTextIcon class="size-4 text-ink2" />
			<h1 class="text-[15px] font-semibold text-ink">Docs</h1>
			<span class="rounded bg-hover px-1.5 text-[11px] text-ink2 tnum">{data.docs.length}</span>
		</nav>
		<Button size="sm" class="ml-auto" onclick={() => newDoc(onlySprint?.id ?? null)}>
			<PlusIcon /> New doc
		</Button>
	</header>

	<div class="flex shrink-0 flex-wrap items-center gap-1 border-b border-line2 px-6 py-2">
		<Button
			variant="ghost"
			class={chip}
			aria-pressed={onlySprint === null}
			onclick={() => (sprintId = null)}
		>
			All
		</Button>
		{#each sprints as sprint (sprint.id)}
			<Button
				variant="ghost"
				class={cn(chip, 'pr-1.5')}
				aria-pressed={onlySprint?.id === sprint.id}
				onclick={() => (sprintId = sprint.id)}
			>
				<CircleDashedIcon class="size-3.5" />
				{sprint.name}
				{#if onlySprint?.id === sprint.id}<XIcon class="size-3" />{/if}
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
			{#if onlySprint === null && (!searching || own.length > 0)}
				<DocSection
					kind="list"
					name={data.list.name}
					docs={own}
					spaceId={data.space.id}
					{searching}
					{location}
					onNew={() => newDoc(null)}
					onArchive={(doc: DocResponse) => void archive(doc)}
				/>
			{/if}
			{#each sprintSections as sprint (sprint.id)}
				{#if !searching || sprint.docs.length > 0}
					<DocSection
						kind="sprint"
						name={sprint.name}
						note={STATUS[sprint.status]}
						docs={sprint.docs}
						spaceId={data.space.id}
						{searching}
						{location}
						anchor={`sprint-${sprint.id}`}
						onNew={() => newDoc(sprint.id)}
						onArchive={(doc: DocResponse) => void archive(doc)}
					/>
				{/if}
			{/each}
		</div>
	</div>
</div>
