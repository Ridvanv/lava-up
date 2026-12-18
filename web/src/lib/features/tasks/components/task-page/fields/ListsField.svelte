<script lang="ts">
	import ListIcon from '@lucide/svelte/icons/list';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import type { TaskGroupLinkResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { saveThenRefresh } from '../save-then-refresh';

	// The lists a task shows in (ClickUp's "Tasks in multiple lists"): its home list, then the other lists
	// it was added to, each removable. "+" adds it to another list of the workspace.
	type Props = { task: TaskResponse; links: readonly TaskGroupLinkResponse[]; disabled?: boolean };
	let { task, links, disabled = false }: Props = $props();

	const app = getAppProvider();
	const shell = getShellState();
	const lists = $derived(
		shell.spaces.flatMap((space) =>
			[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map((list) => ({
				id: list.id,
				name: list.name,
				space: space.name
			}))
		)
	);
	const nameOf = (id: string) => lists.find((list) => list.id === id)?.name ?? 'Another list';
	const linked = $derived(links.map((link) => link.group_id));
	const choices = $derived(
		lists.filter((list) => list.id !== task.group_id && !linked.includes(list.id))
	);
	const CHIP = 'inline-flex h-6 items-center gap-1 rounded-md bg-hover px-1.5 text-[12px] text-ink';

	const add = (groupId: string) =>
		void saveThenRefresh(
			() => app.api.tasks.createTasksLinks(task.id, { group_id: groupId }),
			'Could not add the task to that list.'
		);
	const remove = (groupId: string) =>
		void saveThenRefresh(
			() => app.api.tasks.remove(task.id, groupId),
			'Could not remove the task from that list.'
		);
</script>

<div class="flex min-w-0 flex-wrap items-center gap-1 px-2">
	<span class={CHIP} title="Home list">
		<ListIcon class="size-3 text-ink3" />{nameOf(task.group_id)}
	</span>
	{#each linked as groupId (groupId)}
		<span class="group/list {CHIP}">
			{nameOf(groupId)}
			{#if !disabled}
				<Button
					variant="ghost"
					class="-mr-1 size-4 rounded p-0 text-ink3 opacity-0 group-hover/list:opacity-100 hover:text-bad focus-visible:opacity-100"
					aria-label={`Remove from ${nameOf(groupId)}`}
					onclick={() => remove(groupId)}
				>
					<XIcon class="size-3" />
				</Button>
			{/if}
		</span>
	{/each}
	{#if !disabled}
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				class="flex size-6 items-center justify-center rounded-md text-ink3 hover:bg-hover hover:text-ink"
				aria-label="Add to another list"
			>
				<PlusIcon class="size-3.5" />
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="max-h-72 w-72 overflow-y-auto">
				<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
					Also show in
				</DropdownMenu.Label>
				{#each choices as list (list.id)}
					<DropdownMenu.Item onSelect={() => add(list.id)}>
						<span class="truncate">{list.name}</span>
						<DropdownMenu.Shortcut class="shrink-0 whitespace-nowrap">
							{list.space}
						</DropdownMenu.Shortcut>
					</DropdownMenu.Item>
				{:else}
					<DropdownMenu.Item disabled>No other list</DropdownMenu.Item>
				{/each}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	{/if}
</div>
