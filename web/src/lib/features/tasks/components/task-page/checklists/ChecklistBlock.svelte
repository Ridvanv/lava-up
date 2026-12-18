<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { ChecklistResponse, NestedChecklistItemResponse } from '@lavaup/sdk/rest';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import InlineText from '../InlineText.svelte';
	import { saveThenRefresh } from '../save-then-refresh';
	import ChecklistItemRow from './ChecklistItemRow.svelte';

	// One checklist (ClickUp): name with progress, items (and their sub-items), "Add item" at the end.
	// Ticking an item shows at once and rolls back if the save fails.
	type Props = { checklist: ChecklistResponse; canEdit: boolean };
	let { checklist, canEdit }: Props = $props();

	const app = getAppProvider();
	let draft = $state('');
	/** Ticks not yet confirmed by a reload: item id → done. */
	let pending = $state<Record<string, boolean>>({});

	const all = $derived(checklist.items.flatMap((item) => [item, ...item.items]));
	const isDone = (item: NestedChecklistItemResponse) => pending[item.id] ?? item.done;
	const done = $derived(all.filter(isDone).length);

	function shown(item: NestedChecklistItemResponse): NestedChecklistItemResponse {
		return { ...item, done: isDone(item) };
	}

	async function toggle(item: NestedChecklistItemResponse, next: boolean): Promise<void> {
		pending = { ...pending, [item.id]: next };
		await saveThenRefresh(
			() => app.api.checklists.update(item.id, { done: next }),
			'Could not update the item.'
		);
		pending = Object.fromEntries(Object.entries(pending).filter(([id]) => id !== item.id));
	}

	async function add(): Promise<void> {
		const text = draft.trim();

		if (text === '') return;
		draft = '';
		const saved = await saveThenRefresh(
			() => app.api.checklists.createChecklistsItems(checklist.id, { text }),
			'Could not add the item.'
		);

		if (!saved) draft = text;
	}
</script>

{#snippet row(item: NestedChecklistItemResponse, nested: boolean)}
	<ChecklistItemRow
		item={shown(item)}
		{canEdit}
		{nested}
		onToggle={(next: boolean) => void toggle(item, next)}
		onRename={(text: string) =>
			void saveThenRefresh(
				() => app.api.checklists.update(item.id, { text }),
				'Could not rename the item.'
			)}
		onDelete={() =>
			void saveThenRefresh(
				() => app.api.checklists.deleteChecklistItems(item.id),
				'Could not delete the item.'
			)}
	/>
{/snippet}

<div class="rounded-lg border border-line2">
	<div class="flex h-10 items-center gap-2 border-b border-line2 px-2">
		<div class="min-w-0 flex-1 text-[13px] font-semibold">
			<InlineText
				value={checklist.name}
				label="Checklist name"
				disabled={!canEdit}
				onSave={(name: string) =>
					void saveThenRefresh(
						() => app.api.checklists.rename(checklist.id, { name }),
						'Could not rename the checklist.'
					)}
			/>
		</div>
		<span class="text-[12px] text-ink3 tnum">{done}/{all.length}</span>
		{#if canEdit}
			<DropdownMenu.Root>
				<DropdownMenu.Trigger
					class="flex size-7 items-center justify-center rounded-md text-ink3 hover:bg-hover data-[state=open]:bg-hover"
					aria-label={`Actions for ${checklist.name}`}
				>
					<EllipsisIcon class="size-4" />
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-44">
					<DropdownMenu.Item
						class="text-bad"
						onSelect={() =>
							void saveThenRefresh(
								() => app.api.checklists.deleteChecklists(checklist.id),
								'Could not delete the checklist.'
							)}
					>
						Delete checklist
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		{/if}
	</div>
	<div class="grid p-1">
		{#each checklist.items as item (item.id)}
			{@render row(item, false)}
			{#each item.items as child (child.id)}{@render row(child, true)}{/each}
		{/each}
		{#if canEdit}
			<form
				class="flex items-center gap-2 pl-2"
				onsubmit={(event) => {
					event.preventDefault();
					void add();
				}}
			>
				<PlusIcon class="size-3.5 text-ink3" />
				<Input
					bind:value={draft}
					maxlength={500}
					placeholder="Add item — press Enter"
					aria-label={`New item in ${checklist.name}`}
					class="h-8 flex-1 border-transparent bg-transparent px-1 text-[13px] placeholder:text-ink3 focus-visible:border-line"
				/>
			</form>
		{/if}
	</div>
</div>
