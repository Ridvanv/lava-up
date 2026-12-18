<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import StarIcon from '@lucide/svelte/icons/star';
	import { toast } from 'svelte-sonner';
	import { goto, refreshAll } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { folderDocsHref } from '#lib/features/docs/doc-links.js';
	import { listNameError, suggestListKey } from '#lib/features/lists/create-list.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { FolderNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getShellState } from './shell-state.svelte.js';
	import SidebarArchiveDialog from './SidebarArchiveDialog.svelte';
	import SidebarCreateInput from './SidebarCreateInput.svelte';
	import SidebarItemActions from './SidebarItemActions.svelte';
	import SidebarList from './SidebarList.svelte';
	import SidebarRenameInput from './SidebarRenameInput.svelte';

	// A folder (project) in the sidebar: its lists and their sprints, with ClickUp's hover `+` (a new
	// list in the folder) and `⋯` menu (rename, new list, new doc, its docs, archive).
	type Props = {
		folder: FolderNode;
		spaceId: string;
		/** Every list key of the space, so a new list gets a free one. */
		takenKeys: readonly string[];
		isOpen: (id: string, byDefault: boolean) => boolean;
		toggle: (id: string, byDefault: boolean) => void;
	};
	let { folder, spaceId, takenKeys, isOpen, toggle }: Props = $props();

	const app = getAppProvider();
	const shell = getShellState();
	const user = getUserProvider();
	const row = 'flex h-8 items-center gap-2 rounded-md px-2 text-[13.5px] text-ink hover:bg-hover';
	const open = $derived(isOpen(folder.id, false));
	let creatingList = $state(false);
	let renaming = $state(false);
	let archiving = $state(false);

	/** `+` and "New list": an inline row inside the folder, opened so the new list shows up. */
	function newList(): void {
		if (!open) toggle(folder.id, false);
		creatingList = true;
	}

	async function createList(name: string): Promise<void> {
		await app.api.groups.create(spaceId, {
			name,
			key: suggestListKey(name, takenKeys),
			folder_id: folder.id
		});
		toast.success(`${name} created`);
	}

	async function rename(name: string): Promise<void> {
		renaming = false;
		try {
			await app.api.workspaces.updateFolders(folder.id, { name });
			toast.success(`Renamed to ${name}`);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not rename the folder.'));
		}
	}

	async function archive(): Promise<void> {
		await app.api.workspaces.archiveFoldersArchive(folder.id);
		toast.success(`${folder.name} archived`);
		await refreshAll();
	}
</script>

<li>
	{#if renaming}
		<SidebarRenameInput
			value={folder.name}
			label="Folder name"
			style="padding-left: 24px"
			onSave={(name: string) => void rename(name)}
			onCancel={() => (renaming = false)}
		/>
	{:else}
		<div class="group/item relative">
			<Button
				variant="ghost"
				class={cn('h-auto justify-start pr-14 font-normal', row, 'w-full pl-6')}
				aria-expanded={open}
				onclick={() => toggle(folder.id, false)}
			>
				<ChevronDownIcon
					class={cn('size-3.5 text-ink3 transition-transform', !open && '-rotate-90')}
				/>
				<FolderIcon class="size-4 text-ink2" />
				<span class="truncate">{folder.name}</span>
				{#if shell.isFavorite(folder.id)}<StarIcon class="size-3 fill-warn text-warn" />{/if}
			</Button>
			<SidebarItemActions
				label={folder.name}
				count={folder.lists.length}
				addLabel={`New list in ${folder.name}`}
				onAdd={user.can('groups.manage') ? newList : null}
			>
				{#snippet menu()}
					<DropdownMenu.Item onSelect={() => shell.toggleFavorite(folder.id)}>
						<StarIcon class={shell.isFavorite(folder.id) ? 'fill-warn text-warn' : ''} />
						{shell.isFavorite(folder.id) ? 'Remove from favorites' : 'Add to favorites'}
					</DropdownMenu.Item>
					<DropdownMenu.Item
						disabled={!user.can('workspaces.manage')}
						onSelect={() => (renaming = true)}
					>
						<PencilIcon /> Rename
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item disabled={!user.can('groups.manage')} onSelect={newList}>
						<PlusIcon /> New list
					</DropdownMenu.Item>
					<DropdownMenu.Item
						onSelect={() =>
							(shell.newDoc = { spaceId, folderId: folder.id, listId: null, sprintId: null })}
					>
						<FileTextIcon /> New doc
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => void goto(folderDocsHref(spaceId, folder.id))}>
						<FileTextIcon /> Open docs
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item
						disabled={!user.can('workspaces.manage')}
						onSelect={() => (archiving = true)}
					>
						<ArchiveIcon /> Archive folder
					</DropdownMenu.Item>
				{/snippet}
			</SidebarItemActions>
		</div>
	{/if}
	{#if open}
		<ul>
			{#each folder.lists as list (list.id)}
				<SidebarList
					{list}
					{spaceId}
					depth={2}
					collapsed={!isOpen(list.id, false)}
					onToggle={() => toggle(list.id, false)}
				/>
			{/each}
			{#if creatingList}
				<li>
					<SidebarCreateInput
						label="List name"
						style="padding-left: 44px"
						validate={listNameError}
						onCreate={createList}
						failure="Could not create the list."
						onClose={() => (creatingList = false)}
					/>
				</li>
			{/if}
		</ul>
	{/if}
</li>

<SidebarArchiveDialog bind:open={archiving} kind="folder" name={folder.name} onArchive={archive} />
