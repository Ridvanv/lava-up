<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import InboxIcon from '@lucide/svelte/icons/inbox';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { SprintResponse } from '@lavaup/sdk/rest';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { docsHref, folderDocsHref, projectDocsHref } from '#lib/features/docs/doc-links.js';
	import type { FolderNode, ListNode, SpaceNode, SprintNode } from '../space-tree';

	// The header breadcrumb: every crumb opens a menu to jump somewhere useful (space pages, the folder's
	// and list's other sprints), like ClickUp's location breadcrumb. The sprint itself is the page title.
	type Props = {
		sprint: SprintResponse;
		location: { space: SpaceNode; folder: FolderNode | null; list: ListNode } | null;
	};
	let { sprint, location }: Props = $props();

	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;
	const crumb =
		'inline-flex min-w-0 items-center gap-1 rounded-md px-1.5 py-0.5 text-ink2 outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover data-[state=open]:text-ink';
	const sep = 'shrink-0 text-ink3';
	const openSprint = (id: string) =>
		void goto(resolve('/(protected)/sprints/[sprintId]', { sprintId: id }));
</script>

{#snippet sprintItems(sprints: readonly SprintNode[])}
	{#each sprints as item (item.id)}
		<DropdownMenu.Item onSelect={() => openSprint(item.id)}>
			<StatusIcon category={CATEGORY[item.status]} class="size-3.5" />
			<span class="min-w-0 flex-1 truncate">{item.name}</span>
			{#if item.id === sprint.id}<CheckIcon class="size-3.5 text-lava2" />{:else}<span
					class="text-[11px] text-ink3 tnum"
				>
					{item.taskCount}
				</span>{/if}
		</DropdownMenu.Item>
	{:else}
		<DropdownMenu.Item disabled>No sprints yet</DropdownMenu.Item>
	{/each}
{/snippet}

<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-0.5 text-[14px]">
	{#if location !== null}
		{@const space = location.space}
		<DropdownMenu.Root>
			<DropdownMenu.Trigger class={crumb} aria-label={`Space ${space.name}`}>
				<span
					class="flex size-5 shrink-0 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
					aria-hidden="true"
				>
					{space.name.slice(0, 1).toUpperCase()}
				</span>
				<span class="truncate">{space.name}</span>
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="w-56">
				<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
					{space.name}
				</DropdownMenu.Label>
				<DropdownMenu.Item
					onSelect={() =>
						void goto(resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: space.id }))}
				>
					<InboxIcon /> Backlog
				</DropdownMenu.Item>
				<DropdownMenu.Item onSelect={() => void goto(docsHref(space.id))}>
					<FileTextIcon /> Docs
				</DropdownMenu.Item>
				<DropdownMenu.Item
					onSelect={() =>
						void goto(resolve('/(protected)/spaces/[spaceId]/automations', { spaceId: space.id }))}
				>
					<ZapIcon /> Automations
				</DropdownMenu.Item>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
		<span class={sep}>/</span>

		{#if location.folder !== null}
			{@const folder = location.folder}
			<DropdownMenu.Root>
				<DropdownMenu.Trigger class={crumb} aria-label={`Folder ${folder.name}`}>
					<span class="truncate">{folder.name}</span>
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="start" class="max-h-96 w-64 overflow-y-auto">
					{#each folder.lists as list (list.id)}
						<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
							{list.name}
						</DropdownMenu.Label>
						{@render sprintItems(list.sprints)}
					{/each}
					<DropdownMenu.Separator />
					<DropdownMenu.Item onSelect={() => void goto(folderDocsHref(space.id, folder.id))}>
						<FileTextIcon /> Folder docs
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
			<span class={sep}>/</span>
		{/if}

		<DropdownMenu.Root>
			<DropdownMenu.Trigger class={crumb} aria-label={`List ${location.list.name}`}>
				<span class="truncate">{location.list.name}</span>
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="max-h-96 w-64 overflow-y-auto">
				<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
					Sprints of {location.list.name}
				</DropdownMenu.Label>
				{@render sprintItems(location.list.sprints)}
				<DropdownMenu.Separator />
				<DropdownMenu.Item onSelect={() => void goto(projectDocsHref(space.id, location.list.id))}>
					<FileTextIcon /> List docs
				</DropdownMenu.Item>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
		<span class={sep}>/</span>
	{/if}

	<!-- The current sprint: switch to a sibling sprint of the same list. -->
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class={`${crumb} gap-1.5 text-ink`} aria-label="Switch sprint">
			<StatusIcon category={CATEGORY[sprint.status]} class="size-4 shrink-0" />
			<h1 class="truncate text-[15px] font-semibold text-ink" aria-current="page">{sprint.name}</h1>
			<ChevronDownIcon class="size-3.5 shrink-0 text-ink3" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="max-h-96 w-64 overflow-y-auto">
			{@render sprintItems(location?.list.sprints ?? [])}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
</nav>
