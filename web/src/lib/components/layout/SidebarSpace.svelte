<script lang="ts">
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import { Button } from '#lib/components/ui/button/index.js';
	import { copyText } from '#lib/clipboard.js';
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import LinkIcon from '@lucide/svelte/icons/link';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import StarIcon from '@lucide/svelte/icons/star';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import { toast } from 'svelte-sonner';
	import { goto, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { automationsHref } from '#lib/features/automations/automation-links.js';
	import { docsHref } from '#lib/features/docs/doc-links.js';
	import { listNameError, suggestListKey } from '#lib/features/lists/create-list.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getShellState } from './shell-state.svelte.js';
	import SidebarArchiveDialog from './SidebarArchiveDialog.svelte';
	import SidebarCreateInput from './SidebarCreateInput.svelte';
	import SidebarItemActions from './SidebarItemActions.svelte';
	import SidebarFolder from './SidebarFolder.svelte';
	import SidebarList from './SidebarList.svelte';
	import SidebarRenameInput from './SidebarRenameInput.svelte';

	type Props = {
		space: SpaceNode;
		index: number;
		isOpen: (id: string, byDefault: boolean) => boolean;
		toggle: (id: string, byDefault: boolean) => void;
	};
	let { space, index, isOpen, toggle }: Props = $props();

	const tones = ['bg-lava', 'bg-ok', 'bg-warn', 'bg-info', 'bg-bad'];
	const row = 'flex h-8 items-center gap-2 rounded-md px-2 text-[13.5px] text-ink hover:bg-hover';
	const app = getAppProvider();
	const shell = getShellState();
	const user = getUserProvider();
	const backlogHref = $derived(
		resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: space.id })
	);
	const backlogId = $derived(`backlog:${space.id}`);
	const firstListId = $derived(
		space.lists[0]?.id ?? space.folders.flatMap((folder) => folder.lists)[0]?.id ?? null
	);
	const takenKeys = $derived(
		[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map((list) => list.key)
	);
	/** The inline "New list" row sits where a new root list appears: same indent as a list at the top of a space. */
	const listIndent = 'padding-left: 26px';
	let creatingList = $state(false);

	// The create menu asks for a new list in this space: open the space and its inline row.
	$effect(() => {
		if (shell.newListIn !== space.id) return;
		if (!isOpen(space.id, true)) toggle(space.id, true);
		creatingList = true;
		shell.newListIn = null;
	});
	let renaming = $state(false);
	let archiving = $state(false);

	function addToBacklog(): void {
		const query = firstListId === null ? '' : `?add=${encodeURIComponent(firstListId)}`;

		void goto(`${backlogHref}${query}`);
	}

	/** Copies a link to the space: its Backlog is the space's page. */
	function copyLink(): void {
		copyText(new URL(backlogHref, page.url.origin).toString()).then(
			() => toast.success('Link copied'),
			() => toast.error('Could not copy the link.')
		);
	}

	async function createList(name: string): Promise<void> {
		await app.api.groups.create(space.id, {
			name,
			key: suggestListKey(name, takenKeys),
			folder_id: null
		});
		toast.success(`${name} created`);
	}

	async function renameSpace(name: string): Promise<void> {
		renaming = false;
		try {
			await app.api.workspaces.updateWorkspaces(space.id, { name });
			toast.success(`Renamed to ${name}`);
			await refreshAll(); // the sidebar tree and the page header show the change
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not rename the space.'));
		}
	}

	async function archiveSpace(): Promise<void> {
		await app.api.workspaces.archiveWorkspacesArchive(space.id);
		toast.success(`${space.name} archived`);
		if (page.params['spaceId'] === space.id) await goto(resolve('/(protected)/dashboard'));
		await refreshAll();
	}
</script>

<!-- One space in the sidebar tree: its Backlog, folders and lists. -->
<li>
	<div class="group/item relative">
		{#if renaming}
			<SidebarRenameInput
				value={space.name}
				label="Space name"
				style="padding-left: 8px"
				onSave={renameSpace}
				onCancel={() => (renaming = false)}
			/>
		{:else}
			<Button
				variant="ghost"
				class={cn('h-auto justify-start pr-8 font-normal', row, 'w-full')}
				aria-expanded={isOpen(space.id, true)}
				onclick={() => toggle(space.id, true)}
			>
				<ChevronDownIcon
					class={cn(
						'size-3.5 text-ink3 transition-transform',
						!isOpen(space.id, true) && '-rotate-90'
					)}
				/>
				<span
					class={`flex size-5 items-center justify-center rounded text-[11px] font-semibold text-white ${tones[index % tones.length]}`}
					aria-hidden="true"
				>
					{space.name.slice(0, 1).toUpperCase()}
				</span>
				<span class="truncate">{space.name}</span>
				{#if shell.isFavorite(space.id)}<StarIcon class="size-3 fill-warn text-warn" />{/if}
			</Button>
			<SidebarItemActions label={space.name}>
				{#snippet menu()}
					<DropdownMenu.Item onSelect={() => shell.toggleFavorite(space.id)}>
						<StarIcon class={shell.isFavorite(space.id) ? 'fill-warn text-warn' : ''} />
						{shell.isFavorite(space.id) ? 'Remove from favorites' : 'Add to favorites'}
					</DropdownMenu.Item>
					<DropdownMenu.Item
						disabled={!user.can('workspaces.manage')}
						onSelect={() => (renaming = true)}
					>
						<PencilIcon /> Rename
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={copyLink}>
						<LinkIcon /> Copy link
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item
						disabled={!user.can('groups.manage')}
						onSelect={() => (creatingList = true)}
					>
						<PlusIcon /> New list
					</DropdownMenu.Item>
					<DropdownMenu.Item
						onSelect={() => (shell.newDoc = { spaceId: space.id, listId: null, sprintId: null })}
					>
						<FileTextIcon /> New doc
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => void goto(docsHref(space.id))}>
						<FileTextIcon /> Open docs
					</DropdownMenu.Item>
					<DropdownMenu.Item
						onSelect={() =>
							void goto(resolve('/(protected)/spaces/[spaceId]/settings', { spaceId: space.id }))}
					>
						<Settings2Icon /> Statuses and fields
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item
						disabled={!user.can('workspaces.manage')}
						onSelect={() => (archiving = true)}
					>
						<ArchiveIcon /> Archive space
					</DropdownMenu.Item>
				{/snippet}
			</SidebarItemActions>
		{/if}
	</div>
	{#if isOpen(space.id, true)}
		<ul>
			<li class="group/item relative">
				<a
					href={backlogHref}
					aria-current={page.route.id === '/(protected)/spaces/[spaceId]/backlog' &&
					page.params['spaceId'] === space.id
						? 'page'
						: undefined}
					class={cn(
						row,
						'pr-14 pl-6 aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium'
					)}
				>
					<ArchiveIcon class="size-4 text-ink2" /> Backlog
					{#if shell.isFavorite(backlogId)}<StarIcon class="size-3 fill-warn text-warn" />{/if}
				</a>
				<SidebarItemActions
					label={`${space.name} backlog`}
					addLabel={`New list in ${space.name}`}
					onAdd={user.can('groups.manage') ? () => (creatingList = true) : null}
				>
					{#snippet menu()}
						<DropdownMenu.Item onSelect={() => shell.toggleFavorite(backlogId)}>
							<StarIcon class={shell.isFavorite(backlogId) ? 'fill-warn text-warn' : ''} />
							{shell.isFavorite(backlogId) ? 'Remove from favorites' : 'Add to favorites'}
						</DropdownMenu.Item>
						<DropdownMenu.Item onSelect={copyLink}>
							<LinkIcon /> Copy link
						</DropdownMenu.Item>
						<DropdownMenu.Separator />
						<DropdownMenu.Item disabled={firstListId === null} onSelect={addToBacklog}>
							<PlusIcon /> New task
						</DropdownMenu.Item>
						<DropdownMenu.Item
							onSelect={() => (shell.newDoc = { spaceId: space.id, listId: null, sprintId: null })}
						>
							<FileTextIcon /> New doc
						</DropdownMenu.Item>
					{/snippet}
				</SidebarItemActions>
			</li>
			<li>
				<a
					href={automationsHref(space.id)}
					aria-current={page.route.id?.startsWith('/(protected)/spaces/[spaceId]/automations') ===
						true && page.params['spaceId'] === space.id
						? 'page'
						: undefined}
					class={cn(row, 'pl-6 aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium')}
				>
					<ZapIcon class="size-4 text-ink2" /> Automations
				</a>
			</li>
			<li>
				<a
					href={docsHref(space.id)}
					aria-current={page.route.id?.startsWith('/(protected)/spaces/[spaceId]/docs') === true &&
					page.params['spaceId'] === space.id
						? 'page'
						: undefined}
					class={cn(row, 'pl-6 aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium')}
				>
					<FileTextIcon class="size-4 text-ink2" /> Docs
				</a>
			</li>
			{#each space.folders as folder (folder.id)}
				<SidebarFolder {folder} spaceId={space.id} {takenKeys} {isOpen} {toggle} />
			{/each}
			{#each space.lists as list (list.id)}
				<SidebarList
					{list}
					spaceId={space.id}
					depth={1}
					collapsed={!isOpen(list.id, false)}
					onToggle={() => toggle(list.id, false)}
				/>
			{/each}
			{#if creatingList}
				<li>
					<SidebarCreateInput
						label="List name"
						style={listIndent}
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

<SidebarArchiveDialog
	bind:open={archiving}
	kind="space"
	name={space.name}
	onArchive={archiveSpace}
/>
