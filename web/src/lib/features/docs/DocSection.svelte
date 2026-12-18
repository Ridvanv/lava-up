<script lang="ts">
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListIcon from '@lucide/svelte/icons/list';
	import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { DocResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { docHref } from './doc-links';

	// One group of docs on a Docs page (ClickUp's docs table): a heading with its place, a count and
	// "+", then the docs with where they sit, when they changed and a ⋯ menu.
	type Props = {
		kind: 'space' | 'folder' | 'list' | 'sprint';
		name: string;
		/** Next to the name, e.g. a sprint's status. */
		note?: string | null;
		docs: readonly DocResponse[];
		spaceId: string;
		searching: boolean;
		location: (doc: DocResponse) => string;
		onNew: () => void;
		onArchive: (doc: DocResponse) => void;
		/** The element id, so a link can scroll to the section. */
		anchor?: string | null;
	};
	let {
		kind,
		name,
		note = null,
		docs,
		spaceId,
		searching,
		location,
		onNew,
		onArchive,
		anchor = null
	}: Props = $props();

	const time = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric' });
	const columns = 'grid-cols-[minmax(0,1fr)_14rem_7rem_2.5rem]';
</script>

<section id={anchor ?? undefined} class="grid scroll-mt-4 gap-2" aria-label={name}>
	<h2 class="flex items-center gap-2 text-[13px]">
		<span class="flex items-center gap-1.5 rounded-md bg-hover px-2 py-0.5 font-medium text-ink">
			{#if kind === 'space'}<LayersIcon class="size-3.5 text-ink2" />
			{:else if kind === 'folder'}<FolderIcon class="size-3.5 text-ink2" />
			{:else if kind === 'sprint'}<CircleDashedIcon class="size-3.5 text-ink2" />
			{:else}<ListIcon class="size-3.5 text-ink2" />{/if}
			{name}
		</span>
		{#if note !== null}<span class="text-[12px] text-ink3">{note}</span>{/if}
		<span class="text-ink3 tnum">{docs.length}</span>
		<Button
			variant="ghost"
			size="icon-xs"
			class="text-ink3"
			aria-label={`New doc in ${name}`}
			onclick={onNew}
		>
			<PlusIcon />
		</Button>
	</h2>
	<div class="overflow-hidden rounded-xl border border-line">
		<div
			class={`grid ${columns} items-center gap-3 border-b border-line2 bg-panel px-4 py-2 text-[12px] text-ink3`}
		>
			<span>Name</span><span>Location</span><span>Updated</span><span></span>
		</div>
		{#each docs as doc (doc.id)}
			<div
				class={`group/row grid min-h-[44px] ${columns} items-center gap-3 border-b border-line2 px-4 text-[13.5px] last:border-b-0 hover:bg-hover/40`}
			>
				<a
					href={docHref(spaceId, doc.id)}
					class="flex min-w-0 items-center gap-2.5 font-medium text-ink hover:text-lava2"
				>
					<FileTextIcon class="size-4 shrink-0 text-info" />
					<span class="truncate">{doc.name}</span>
				</a>
				<span class="truncate text-[12.5px] text-ink3">{location(doc)}</span>
				<span class="text-[12.5px] text-ink3 tnum">{time.format(new Date(doc.updated_at))}</span>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						class="flex size-7 items-center justify-center rounded-md text-ink3 opacity-0 group-hover/row:opacity-100 hover:bg-hover hover:text-ink focus-visible:opacity-100 data-[state=open]:opacity-100"
						aria-label={`More for ${doc.name}`}
					>
						<MoreHorizontalIcon class="size-4" />
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="end" class="w-44">
						<DropdownMenu.Item onSelect={() => onArchive(doc)}>Archive doc</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
		{:else}
			<div class="flex items-center gap-3 px-4 py-5 text-[12.5px] text-ink3">
				{searching ? 'No doc matches.' : 'No docs here yet.'}
				{#if !searching}
					<Button variant="secondary" size="sm" onclick={onNew}>
						<PlusIcon /> New doc
					</Button>
				{/if}
			</div>
		{/each}
	</div>
</section>
