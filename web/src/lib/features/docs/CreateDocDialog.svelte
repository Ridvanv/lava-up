<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListIcon from '@lucide/svelte/icons/list';
	import { toast } from 'svelte-sonner';
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { docHref } from './doc-links';

	// A new doc in the space itself, in one of its folders (projects), in one of its lists or in one of
	// a list's sprints, opened on its first page.
	type Named = { readonly id: string; readonly name: string };
	type List = Named & { readonly sprints?: readonly Named[] };
	type Props = {
		open: boolean;
		space: Named;
		/** Folders with their lists. */
		folders?: readonly (Named & { readonly lists: readonly List[] })[];
		/** Lists outside any folder. */
		lists: readonly List[];
		/** Where it starts: a folder, a list (and a sprint of it), or none of them for the space. */
		folderId?: string | null;
		listId?: string | null;
		sprintId?: string | null;
	};
	let {
		open = $bindable(false),
		space,
		folders = [],
		lists,
		folderId = null,
		listId = null,
		sprintId = null
	}: Props = $props();

	/** Exactly one of: the space (all null), a folder, a list, or a list's sprint. */
	type Place = { folder: string | null; list: string | null; sprint: string | null };

	const app = getAppProvider();
	let name = $state('');
	let where = $state<Place>({ folder: null, list: null, sprint: null });
	let error = $state<string | null>(null);
	let busy = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	const allLists = $derived([...folders.flatMap((folder) => folder.lists), ...lists]);
	const whereFolder = $derived(folders.find((folder) => folder.id === where.folder) ?? null);
	const whereList = $derived(allLists.find((list) => list.id === where.list) ?? null);
	const whereSprint = $derived(
		whereList?.sprints?.find((item) => item.id === where.sprint) ?? null
	);
	const whereName = $derived(
		whereFolder !== null
			? whereFolder.name
			: whereList === null
				? space.name
				: whereSprint === null
					? whereList.name
					: `${whereList.name} › ${whereSprint.name}`
	);
	const whereKind = $derived(
		whereFolder !== null
			? 'Folder'
			: whereList === null
				? 'Space'
				: whereSprint === null
					? 'List'
					: 'Sprint'
	);

	const at = (folder: string | null, list: string | null = null, sprint: string | null = null) => {
		where = { folder, list, sprint };
	};
	const isAt = (folder: string | null, list: string | null = null, sprint: string | null = null) =>
		where.folder === folder && where.list === list && where.sprint === sprint;

	$effect(() => {
		if (!open) return;
		untrack(() => {
			name = '';
			where =
				listId !== null
					? { folder: null, list: listId, sprint: sprintId }
					: { folder: folderId, list: null, sprint: null };
			error = null;
		});
	});

	async function create(): Promise<void> {
		const trimmed = name.trim();

		if (trimmed === '') {
			error = 'Give the doc a name.';

			return;
		}
		busy = true;
		try {
			const doc = await app.api.docs.createWorkspacesDocs(space.id, {
				name: trimmed,
				group_id: where.list,
				sprint_id: where.list === null ? null : where.sprint,
				folder_id: where.list === null ? where.folder : null
			});
			const page = await app.api.docs.createDocsPages(doc.id, {
				title: trimmed,
				body: '',
				parent_page_id: null
			});

			busy = false;
			// Open it first, then close: closing can unmount this dialog (the shell's "New doc").
			await goto(docHref(space.id, doc.id, page.id));
			open = false;
		} catch (problem) {
			busy = false;
			toast.error(describeApiError(problem, 'Could not create the doc.'));
		}
	}

	const check = 'ml-auto size-3.5 text-lava2';
</script>

{#snippet listItems(list: List, indent: string)}
	<DropdownMenu.Item class={indent} onSelect={() => at(null, list.id)}>
		<ListIcon class="size-4 text-ink3" />{list.name}
		{#if isAt(null, list.id)}<CheckIcon class={check} />{/if}
	</DropdownMenu.Item>
	{#each list.sprints ?? [] as item (item.id)}
		<DropdownMenu.Item
			class={indent === '' ? 'pl-7' : 'pl-11'}
			onSelect={() => at(null, list.id, item.id)}
		>
			<CircleDashedIcon class="size-3.5 text-ink3" />{item.name}
			{#if isAt(null, list.id, item.id)}<CheckIcon class={check} />{/if}
		</DropdownMenu.Item>
	{/each}
{/snippet}

<Dialog.Root bind:open>
	<Dialog.Content
		class="border-line sm:max-w-[460px]"
		onOpenAutoFocus={(event: Event) => {
			event.preventDefault();
			input?.focus();
		}}
	>
		<Dialog.Header>
			<Dialog.Title>New doc</Dialog.Title>
			<Dialog.Description>
				Notes, specs and meeting pages, next to the work. Add pages inside it as it grows.
			</Dialog.Description>
		</Dialog.Header>
		<form
			class="grid gap-3.5"
			onsubmit={(event) => {
				event.preventDefault();
				void create();
			}}
		>
			<label class="grid gap-1.5">
				<span class="text-[12.5px] font-medium text-ink">Name</span>
				<input
					bind:this={input}
					bind:value={name}
					maxlength={100}
					placeholder="Release notes"
					aria-invalid={error !== null}
					class="h-9 w-full rounded-lg border border-line bg-card2/45 px-2.5 text-[13.5px] text-ink outline-none placeholder:text-ink3 focus-visible:border-lava aria-invalid:border-bad"
				/>
				{#if error !== null}<span class="text-[12px] text-bad">{error}</span>{/if}
			</label>
			<div class="grid gap-1.5">
				<span class="text-[12.5px] font-medium text-ink">In</span>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						class="flex h-9 w-full items-center gap-2 rounded-lg border border-line bg-card2/45 px-2.5 text-[13.5px] text-ink outline-none focus-visible:border-lava"
					>
						{#if whereKind === 'Space'}<LayersIcon class="size-4 text-ink3" />
						{:else if whereKind === 'Folder'}<FolderIcon class="size-4 text-ink3" />
						{:else if whereKind === 'Sprint'}<CircleDashedIcon class="size-4 text-ink3" />
						{:else}<ListIcon class="size-4 text-ink3" />{/if}
						<span class="truncate">{whereName}</span>
						<span class="shrink-0 text-[12px] text-ink3">{whereKind}</span>
						<ChevronDownIcon class="ml-auto size-4 text-ink3" />
					</DropdownMenu.Trigger>
					<DropdownMenu.Content
						align="start"
						class="max-h-80 w-(--bits-dropdown-menu-anchor-width) overflow-y-auto"
					>
						<DropdownMenu.Item onSelect={() => at(null)}>
							<LayersIcon class="size-4 text-ink3" />{space.name}
							<span class="text-[11.5px] text-ink3">whole space</span>
							{#if isAt(null)}<CheckIcon class={check} />{/if}
						</DropdownMenu.Item>
						{#if folders.length > 0 || lists.length > 0}<DropdownMenu.Separator />{/if}
						{#each folders as folder (folder.id)}
							<DropdownMenu.Item onSelect={() => at(folder.id)}>
								<FolderIcon class="size-4 text-ink3" />{folder.name}
								{#if isAt(folder.id)}<CheckIcon class={check} />{/if}
							</DropdownMenu.Item>
							{#each folder.lists as list (list.id)}
								{@render listItems(list, 'pl-7')}
							{/each}
						{/each}
						{#each lists as list (list.id)}
							{@render listItems(list, '')}
						{/each}
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
			<Dialog.Footer>
				<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={busy} class={cn(busy && 'gap-2')}>
					{#if busy}<Spinner /> Creating…{:else}Create doc{/if}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
