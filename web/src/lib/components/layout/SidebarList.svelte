<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { copyText } from '#lib/clipboard.js';
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import LinkIcon from '@lucide/svelte/icons/link';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlayIcon from '@lucide/svelte/icons/play';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import ChartPieIcon from '@lucide/svelte/icons/chart-pie';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import StarIcon from '@lucide/svelte/icons/star';
	import UsersIcon from '@lucide/svelte/icons/users';
	import { toast } from 'svelte-sonner';
	import { goto, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { projectDocsHref } from '#lib/features/docs/doc-links.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import CreateSprintDialog from '#lib/features/sprints/components/CreateSprintDialog.svelte';
	import ListMembersDialog from '#lib/features/lists/components/ListMembersDialog.svelte';
	import type { ListNode, SprintNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getShellState } from './shell-state.svelte.js';
	import SidebarItemActions from './SidebarItemActions.svelte';
	import SidebarArchiveDialog from './SidebarArchiveDialog.svelte';
	import SidebarRenameInput from './SidebarRenameInput.svelte';

	type Props = {
		list: ListNode;
		spaceId: string;
		depth: number;
		collapsed: boolean;
		onToggle: () => void;
	};
	let { list, spaceId, depth, collapsed, onToggle }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const shell = getShellState();
	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;
	const listIndent = $derived(`padding-left: ${String(8 + depth * 18)}px`);
	const sprintIndent = $derived(`padding-left: ${String(30 + depth * 18)}px`);

	/** The item being renamed inline: this list's id or one of its sprints' ids. */
	let renaming = $state<string | null>(null);
	let archiving = $state(false);
	let managingPeople = $state(false);
	let creatingSprint = $state(false);

	const sprintHref = (sprint: SprintNode) =>
		resolve('/(protected)/sprints/[sprintId]', { sprintId: sprint.id });
	const backlogHref = $derived(resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId }));

	async function save(work: () => Promise<unknown>, done: string): Promise<void> {
		try {
			await work();
			toast.success(done);
			await refreshAll(); // the sidebar tree and the open page show the change
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the change.'));
		}
	}

	function renameList(name: string): void {
		renaming = null;
		void save(() => app.api.groups.update(list.id, { name }), `Renamed to ${name}`);
	}

	function renameSprint(sprint: SprintNode, name: string): void {
		renaming = null;
		void save(() => app.api.sprints.update(sprint.id, { name }), `Renamed to ${name}`);
	}

	function startSprint(sprint: SprintNode): void {
		void save(() => app.api.sprints.start(sprint.id), `${sprint.name} started`);
	}

	/** Archiving hides the list; a page showing one of its sprints moves to the dashboard first. */
	async function archiveList(): Promise<void> {
		await app.api.groups.archive(list.id);
		toast.success(`${list.name} archived`);
		if (list.sprints.some((sprint) => sprint.id === page.params['sprintId']))
			await goto(resolve('/(protected)/dashboard'));
		await refreshAll();
	}

	function copyLink(path: string): void {
		copyText(new URL(path, page.url.origin).toString()).then(
			() => toast.success('Link copied'),
			() => toast.error('Could not copy the link.')
		);
	}

	/** `+` on a list: a new task in this list's backlog. On a sprint: a new task in that sprint. */
	const addToList = () => goto(`${backlogHref}?add=${encodeURIComponent(list.id)}`);
	const addToSprint = (sprint: SprintNode) => goto(`${sprintHref(sprint)}?add=task`);
	/** This project's Docs page is open. */
	const docsOpen = $derived(
		page.route.id === '/(protected)/spaces/[spaceId]/lists/[listId]/docs' &&
			page.params['listId'] === list.id
	);
	/** "New doc" in this list, or in one of its sprints. */
	const newDoc = (sprintId: string | null) =>
		(shell.newDoc = { spaceId, listId: list.id, sprintId });
</script>

{#snippet favoriteItem(id: string)}
	<DropdownMenu.Item onSelect={() => shell.toggleFavorite(id)}>
		<StarIcon class={shell.isFavorite(id) ? 'fill-warn text-warn' : ''} />
		{shell.isFavorite(id) ? 'Remove from favorites' : 'Add to favorites'}
	</DropdownMenu.Item>
{/snippet}

<li>
	{#if renaming === list.id}
		<SidebarRenameInput
			value={list.name}
			label="List name"
			style={listIndent}
			onSave={renameList}
			onCancel={() => (renaming = null)}
		/>
	{:else}
		<div class="group/item relative">
			<Button
				variant="ghost"
				class="flex h-8 w-full items-center justify-start gap-2 rounded-md pr-14 text-[13.5px] font-normal text-ink hover:bg-hover"
				style={listIndent}
				aria-expanded={!collapsed}
				onclick={onToggle}
			>
				<ChevronDownIcon
					class={cn('size-3.5 text-ink3 transition-transform', collapsed && '-rotate-90')}
				/>
				<ListTodoIcon class="size-4 text-ink2" />
				<span class="truncate">{list.name}</span>
				{#if shell.isFavorite(list.id)}<StarIcon class="size-3 fill-warn text-warn" />{/if}
			</Button>
			<SidebarItemActions
				label={list.name}
				count={list.sprints.length}
				addLabel={`New task in ${list.name}`}
				onAdd={() => void addToList()}
			>
				{#snippet menu()}
					{@render favoriteItem(list.id)}
					<DropdownMenu.Item
						disabled={!user.can('groups.manage')}
						onSelect={() => (renaming = list.id)}
					>
						<PencilIcon /> Rename
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item onSelect={() => void addToList()}>
						<PlusIcon /> New task
					</DropdownMenu.Item>
					<DropdownMenu.Item
						disabled={!user.can('sprints.manage')}
						onSelect={() => (creatingSprint = true)}
					>
						<PlusIcon /> New sprint
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => newDoc(null)}>
						<FileTextIcon /> New doc
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => void goto(projectDocsHref(spaceId, list.id))}>
						<FileTextIcon /> Open docs
					</DropdownMenu.Item>
					<DropdownMenu.Item
						disabled={!user.can('groups.manage')}
						onSelect={() => (managingPeople = true)}
					>
						<UsersIcon /> Manage people
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => void goto(backlogHref)}>
						<ArchiveIcon /> Open backlog
					</DropdownMenu.Item>
					<DropdownMenu.Item
						onSelect={() =>
							void goto(
								resolve('/(protected)/spaces/[spaceId]/lists/[listId]/settings', {
									spaceId,
									listId: list.id
								})
							)}
					>
						<Settings2Icon /> Statuses and fields
					</DropdownMenu.Item>
					<DropdownMenu.Item
						onSelect={() =>
							void goto(
								resolve('/(protected)/spaces/[spaceId]/lists/[listId]/overview', {
									spaceId,
									listId: list.id
								})
							)}
					>
						<ChartPieIcon /> Overview and reports
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item
						disabled={!user.can('groups.manage')}
						onSelect={() => (archiving = true)}
					>
						<ArchiveIcon /> Archive list
					</DropdownMenu.Item>
				{/snippet}
			</SidebarItemActions>
		</div>
	{/if}

	{#if !collapsed}
		<ul>
			<li>
				<a
					href={projectDocsHref(spaceId, list.id)}
					aria-current={docsOpen ? 'page' : undefined}
					class="flex h-8 items-center gap-2 rounded-md text-[13.5px] text-ink2 hover:bg-hover hover:text-ink aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium aria-[current=page]:text-ink"
					style={sprintIndent}
				>
					<FileTextIcon class="size-3.5" /> Docs
				</a>
			</li>
			{#each list.sprints as sprint (sprint.id)}
				{@const active = page.params['sprintId'] === sprint.id}
				<li>
					{#if renaming === sprint.id}
						<SidebarRenameInput
							value={sprint.name}
							label="Sprint name"
							style={sprintIndent}
							onSave={(name: string) => renameSprint(sprint, name)}
							onCancel={() => (renaming = null)}
						/>
					{:else}
						<div class="group/item relative">
							<a
								href={sprintHref(sprint)}
								aria-current={active ? 'page' : undefined}
								class="relative flex h-8 items-center gap-2 rounded-md pr-14 text-[13.5px] text-ink hover:bg-hover aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium aria-[current=page]:before:absolute aria-[current=page]:before:inset-y-1 aria-[current=page]:before:-left-1 aria-[current=page]:before:w-0.5 aria-[current=page]:before:rounded aria-[current=page]:before:bg-lava2"
								style={sprintIndent}
							>
								<StatusIcon category={CATEGORY[sprint.status]} class="size-3.5" />
								<span class="truncate">{sprint.name}</span>
								{#if shell.isFavorite(sprint.id)}<StarIcon
										class="size-3 fill-warn text-warn"
									/>{/if}
							</a>
							<SidebarItemActions
								label={sprint.name}
								count={sprint.taskCount}
								addLabel={`New task in ${sprint.name}`}
								onAdd={() => void addToSprint(sprint)}
							>
								{#snippet menu()}
									{@render favoriteItem(sprint.id)}
									<DropdownMenu.Item
										disabled={!user.can('sprints.manage')}
										onSelect={() => (renaming = sprint.id)}
									>
										<PencilIcon /> Rename
									</DropdownMenu.Item>
									<DropdownMenu.Item onSelect={() => copyLink(sprintHref(sprint))}>
										<LinkIcon /> Copy link
									</DropdownMenu.Item>
									<DropdownMenu.Separator />
									<DropdownMenu.Item onSelect={() => void addToSprint(sprint)}>
										<PlusIcon /> New task
									</DropdownMenu.Item>
									<DropdownMenu.Item onSelect={() => newDoc(sprint.id)}>
										<FileTextIcon /> New doc
									</DropdownMenu.Item>
									<DropdownMenu.Item
										onSelect={() => void goto(projectDocsHref(spaceId, list.id, sprint.id))}
									>
										<FileTextIcon /> Sprint docs
									</DropdownMenu.Item>
									{#if sprint.status === 'planned'}
										<DropdownMenu.Item
											disabled={!user.can('sprints.manage')}
											onSelect={() => startSprint(sprint)}
										>
											<PlayIcon /> Start sprint
										</DropdownMenu.Item>
									{/if}
								{/snippet}
							</SidebarItemActions>
						</div>
					{/if}
				</li>
			{/each}
			<li>
				<Button
					variant="ghost"
					class="flex h-8 w-full items-center justify-start gap-2 text-[13px] font-normal text-ink3 hover:text-ink"
					style={sprintIndent}
					disabled={!user.can('sprints.manage')}
					title={user.can('sprints.manage') ? undefined : 'You need the sprints.manage permission'}
					onclick={() => (creatingSprint = true)}
				>
					<PlusIcon class="size-3.5" /> Create Sprint
				</Button>
			</li>
		</ul>
	{/if}
</li>

<CreateSprintDialog bind:open={creatingSprint} groupId={list.id} listName={list.name} />
<SidebarArchiveDialog bind:open={archiving} kind="list" name={list.name} onArchive={archiveList} />
<ListMembersDialog
	bind:open={managingPeople}
	groupId={list.id}
	workspaceId={spaceId}
	listName={list.name}
/>
