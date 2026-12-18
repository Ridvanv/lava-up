<script lang="ts">
	import CalendarRangeIcon from '@lucide/svelte/icons/calendar-range';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import LinkIcon from '@lucide/svelte/icons/link';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import StarIcon from '@lucide/svelte/icons/star';
	import UsersIcon from '@lucide/svelte/icons/users';
	import { toast } from 'svelte-sonner';
	import { goto, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { copyText } from '#lib/clipboard.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { docHref, docsHref } from '#lib/features/docs/doc-links.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getShellState } from './shell-state.svelte.js';
	import SidebarItemActions from './SidebarItemActions.svelte';
	import SidebarRenameInput from './SidebarRenameInput.svelte';

	/**
	 * The team space (ClickUp's "Team & Company"): one per workspace, above the spaces. It holds the
	 * company-wide Planning and the team's docs. `team` is null until a manager sets it up.
	 */
	type Props = {
		team: SpaceNode | null;
		isOpen: (id: string, byDefault: boolean) => boolean;
		toggle: (id: string, byDefault: boolean) => void;
	};
	let { team, isOpen, toggle }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const shell = getShellState();
	const row = 'flex h-8 items-center gap-2 rounded-md px-2 text-[13.5px] text-ink hover:bg-hover';
	const child = cn(row, 'pl-6 aria-[current=page]:bg-lava/15 aria-[current=page]:font-medium');
	let renaming = $state(false);
	let creating = $state(false);

	const planningHref = $derived(
		team === null ? null : resolve('/(protected)/spaces/[spaceId]/planning', { spaceId: team.id })
	);
	const inTeam = $derived(team !== null && page.params['spaceId'] === team.id);

	function newDoc(): void {
		if (team !== null) shell.newDoc = { spaceId: team.id, listId: null, sprintId: null };
	}

	function openDocs(): void {
		if (team !== null) void goto(docsHref(team.id));
	}

	function copyLink(): void {
		if (planningHref === null) return;
		copyText(new URL(planningHref, page.url.origin).toString()).then(
			() => toast.success('Link copied'),
			() => toast.error('Could not copy the link.')
		);
	}

	async function rename(name: string): Promise<void> {
		renaming = false;
		if (team === null) return;
		try {
			await app.api.workspaces.updateWorkspaces(team.id, { name });
			toast.success(`Renamed to ${name}`);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not rename the team.'));
		}
	}

	async function setUp(): Promise<void> {
		creating = true;
		try {
			await app.api.workspaces.createTeam({ name: 'Team' });
			toast.success('Team created');
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not set up the team.'));
		} finally {
			creating = false;
		}
	}
</script>

{#if team === null}
	{#if user.can('workspaces.manage')}
		<Button
			variant="ghost"
			class={cn(row, 'mt-1 h-auto w-full justify-start font-normal text-ink2')}
			disabled={creating}
			onclick={() => void setUp()}
		>
			<UsersIcon class="size-4" /> Set up Team (planning & docs)
		</Button>
	{/if}
{:else}
	<ul class="mt-1">
		<li>
			<div class="group/item relative">
				{#if renaming}
					<SidebarRenameInput
						value={team.name}
						label="Team name"
						style="padding-left: 8px"
						onSave={rename}
						onCancel={() => (renaming = false)}
					/>
				{:else}
					<Button
						variant="ghost"
						class={cn('h-auto w-full justify-start pr-14 font-normal', row)}
						aria-expanded={isOpen(team.id, true)}
						onclick={() => toggle(team.id, true)}
					>
						<ChevronDownIcon
							class={cn(
								'size-3.5 text-ink3 transition-transform',
								!isOpen(team.id, true) && '-rotate-90'
							)}
						/>
						<span
							class="flex size-5 items-center justify-center rounded bg-lava text-white"
							aria-hidden="true"
						>
							<UsersIcon class="size-3" />
						</span>
						<span class={cn('truncate', inTeam && 'font-medium')}>{team.name}</span>
						{#if shell.isFavorite(team.id)}<StarIcon class="size-3 fill-warn text-warn" />{/if}
					</Button>
					<SidebarItemActions label={team.name} addLabel={`New doc in ${team.name}`} onAdd={newDoc}>
						{#snippet menu()}
							<DropdownMenu.Item onSelect={() => shell.toggleFavorite(team.id)}>
								<StarIcon class={shell.isFavorite(team.id) ? 'fill-warn text-warn' : ''} />
								{shell.isFavorite(team.id) ? 'Remove from favorites' : 'Add to favorites'}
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
							<DropdownMenu.Item onSelect={newDoc}>
								<FileTextIcon /> New doc
							</DropdownMenu.Item>
							<DropdownMenu.Item onSelect={openDocs}>
								<FileTextIcon /> Open docs
							</DropdownMenu.Item>
						{/snippet}
					</SidebarItemActions>
				{/if}
			</div>
			{#if isOpen(team.id, true)}
				<ul>
					{#if planningHref !== null && team.planningGroupId !== null}
						<li>
							<a
								href={planningHref}
								aria-current={page.route.id === '/(protected)/spaces/[spaceId]/planning' && inTeam
									? 'page'
									: undefined}
								class={child}
							>
								<CalendarRangeIcon class="size-4 text-lava2" /> Planning
							</a>
						</li>
					{/if}
					{#each team.docs as doc (doc.id)}
						<li>
							<a
								href={docHref(team.id, doc.id)}
								aria-current={page.params['docId'] === doc.id ? 'page' : undefined}
								class={child}
							>
								<FileTextIcon class="size-4 text-info" />
								<span class="truncate">{doc.name}</span>
							</a>
						</li>
					{/each}
					<li>
						<a
							href={docsHref(team.id)}
							aria-current={page.route.id === '/(protected)/spaces/[spaceId]/docs' && inTeam
								? 'page'
								: undefined}
							class={cn(child, 'text-ink2')}
						>
							<FileTextIcon class="size-4 text-ink3" /> All docs
						</a>
					</li>
				</ul>
			{/if}
		</li>
	</ul>
{/if}
