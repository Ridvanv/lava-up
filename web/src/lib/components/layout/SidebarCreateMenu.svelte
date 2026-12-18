<script lang="ts">
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import ListPlusIcon from '@lucide/svelte/icons/list-plus';
	import MessageSquarePlusIcon from '@lucide/svelte/icons/message-square-plus';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import CreateSprintDialog from '#lib/features/sprints/components/CreateSprintDialog.svelte';
	import { locateSprint, type ListNode } from '#lib/features/sprints/space-tree.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { getShellState } from './shell-state.svelte.js';

	const shell = getShellState();
	const user = getUserProvider();
	const spaces = $derived(shell.spaces.filter((space) => !space.isTeam));
	const listsOf = (space: (typeof spaces)[number]): readonly ListNode[] => [
		...space.lists,
		...space.folders.flatMap((folder) => folder.lists)
	];
	/** The space on screen: from the route, or the sprint being viewed. */
	const currentSpaceId = $derived.by(() => {
		const spaceId = page.params['spaceId'];

		if (spaceId !== undefined) return spaceId;
		const sprintId = page.params['sprintId'];

		return sprintId === undefined ? null : (locateSprint(shell.spaces, sprintId)?.space.id ?? null);
	});
	/** "New doc" goes to the space on screen, else the first space. */
	const docSpace = $derived(currentSpaceId ?? spaces[0]?.id ?? null);
	let sprintFor = $state<ListNode | null>(null);
	let sprintOpen = $state(false);

	function newList(spaceId: string): void {
		shell.sidebarOpen = true;
		shell.newListIn = spaceId;
	}

	function newSprint(list: ListNode): void {
		sprintFor = list;
		sprintOpen = true;
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex h-7 items-center gap-0.5 rounded-md border border-line px-1.5 text-ink2 outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover"
		aria-label="Create"
	>
		<PlusIcon class="size-4" /><ChevronDownIcon class="size-3" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-60">
		<DropdownMenu.Item disabled={shell.createTask === null} onSelect={() => shell.createTask?.()}>
			<ListChecksIcon /> New task
			{#if shell.createTask === null}<DropdownMenu.Shortcut>
					Open a sprint
				</DropdownMenu.Shortcut>{/if}
		</DropdownMenu.Item>
		<DropdownMenu.Item
			disabled={docSpace === null}
			onSelect={() => {
				if (docSpace !== null) shell.newDoc = { spaceId: docSpace, listId: null, sprintId: null };
			}}
		>
			<FileTextIcon /> New doc
		</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={() => void goto(`${resolve('/(protected)/chat')}?new=1`)}>
			<MessageSquarePlusIcon /> New channel
		</DropdownMenu.Item>
		<DropdownMenu.Separator />
		<DropdownMenu.Sub>
			<DropdownMenu.SubTrigger disabled={!user.can('groups.manage') || spaces.length === 0}>
				<ListPlusIcon /> New list
			</DropdownMenu.SubTrigger>
			<DropdownMenu.SubContent class="w-56">
				<DropdownMenu.Label class="text-[11px] text-ink3">In space</DropdownMenu.Label>
				{#each spaces as space (space.id)}
					<DropdownMenu.Item onSelect={() => newList(space.id)}>
						<LayersIcon />
						<span class="truncate">{space.name}</span>
						{#if space.id === currentSpaceId}<DropdownMenu.Shortcut>
								Here
							</DropdownMenu.Shortcut>{/if}
					</DropdownMenu.Item>
				{/each}
			</DropdownMenu.SubContent>
		</DropdownMenu.Sub>
		<DropdownMenu.Sub>
			<DropdownMenu.SubTrigger disabled={!user.can('sprints.manage') || spaces.length === 0}>
				<CircleDashedIcon /> New sprint
			</DropdownMenu.SubTrigger>
			<DropdownMenu.SubContent class="max-h-80 w-60 overflow-y-auto">
				{#each spaces as space (space.id)}
					{#if listsOf(space).length > 0}
						<DropdownMenu.Label class="text-[11px] text-ink3">{space.name}</DropdownMenu.Label>
						{#each listsOf(space) as list (list.id)}
							<DropdownMenu.Item onSelect={() => newSprint(list)}>
								<ListChecksIcon />
								<span class="truncate">{list.name}</span>
							</DropdownMenu.Item>
						{/each}
					{/if}
				{/each}
			</DropdownMenu.SubContent>
		</DropdownMenu.Sub>
		<DropdownMenu.Item
			disabled={!user.can('workspaces.manage')}
			onSelect={() => {
				shell.sidebarOpen = true;
				shell.creatingSpace = true;
			}}
		>
			<PlusIcon /> New space
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>

{#if sprintFor !== null}
	<CreateSprintDialog bind:open={sprintOpen} groupId={sprintFor.id} listName={sprintFor.name} />
{/if}
