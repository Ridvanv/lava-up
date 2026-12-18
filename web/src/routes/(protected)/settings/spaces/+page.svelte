<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ArchiveRestoreIcon from '@lucide/svelte/icons/archive-restore';
	import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import UsersRoundIcon from '@lucide/svelte/icons/users-round';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';
	import { untrack } from 'svelte';
	import { goto, invalidate, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { colorFor } from '#lib/components/custom/color-picker/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import ArchivedItems from '#lib/features/settings/spaces/ArchivedItems.svelte';
	import NewSpaceDialog from '#lib/features/settings/spaces/NewSpaceDialog.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import SpaceDetails from '#lib/features/settings/spaces/SpaceDetails.svelte';
	import SpaceFeatures from '#lib/features/settings/spaces/SpaceFeatures.svelte';
	import SpaceMembers from '#lib/features/settings/spaces/SpaceMembers.svelte';
	import TagManager from '#lib/features/settings/spaces/TagManager.svelte';
	import TeamPlanningSettings from '#lib/features/settings/spaces/TeamPlanningSettings.svelte';
	import WorkspaceTile from '#lib/features/settings/WorkspaceTile.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();
	const reload = () => invalidate('settings:space');
	// A rename, a new space or a restore also changes the sidebar tree, which comes from the layout.
	const reloadAll = () => refreshAll();

	let creating = $state(untrack(() => page.url.searchParams.get('new') === '1'));
	let confirmArchive = $state<string | null>(null);
	let busy = $state(false);

	const listsOf = (space: SpaceNode) => [
		...space.lists,
		...space.folders.flatMap((folder) => folder.lists)
	];
	const takenKeys = $derived(
		data.spaces.flatMap((space) => listsOf(space).map((list) => list.key))
	);
	const rows = $derived(
		data.spaces.map((space) => {
			const lists = listsOf(space);

			return {
				space,
				lists: lists.length,
				folders: space.folders.length,
				active: lists.flatMap((list) => list.sprints).filter((sprint) => sprint.status === 'active')
					.length
			};
		})
	);

	async function act(work: () => Promise<unknown>, done: string): Promise<void> {
		busy = true;
		try {
			await work();
			toast.success(done);
			confirmArchive = null;
			await reloadAll();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the change.'));
		} finally {
			busy = false;
		}
	}
</script>

{#if data.space === null}
	<SettingsPage
		title="Spaces"
		description="Spaces group a team's or product's lists, sprints and docs. Create them here with a starting structure, or open one to change its settings."
	>
		{#snippet actions()}
			<Button onclick={() => (creating = true)}><PlusIcon /> New space</Button>
		{/snippet}

		<SettingsCard>
			<div class="-mx-5 -my-4">
				<Table.Root class="text-[13px]">
					<Table.Header>
						<Table.Row class="border-b border-line2 text-left text-[11.5px] font-medium text-ink3">
							<Table.Head class="px-5 py-2.5 font-medium">Space</Table.Head>
							<Table.Head class="px-3 py-2.5 text-right font-medium">Folders</Table.Head>
							<Table.Head class="px-3 py-2.5 text-right font-medium">Lists</Table.Head>
							<Table.Head class="px-3 py-2.5 text-right font-medium">Active sprints</Table.Head>
							<Table.Head class="px-5 py-2.5"><span class="sr-only">Actions</span></Table.Head>
						</Table.Row>
					</Table.Header>
					<Table.Body class="divide-y divide-line2">
						{#each rows as row (row.space.id)}
							<Table.Row class="group/row hover:bg-hover/40">
								<Table.Cell class="px-5 py-2.5">
									<a
										href="?space={row.space.id}"
										class="flex items-center gap-2.5 font-medium text-ink hover:underline"
									>
										<WorkspaceTile name={row.space.name} color={colorFor(row.space.id)} size="sm" />
										{row.space.name}
										{#if row.space.isTeam}
											<Badge variant="secondary" class="gap-1">
												<UsersRoundIcon /> Team
											</Badge>
										{/if}
									</a>
								</Table.Cell>
								<Table.Cell class="px-3 py-2.5 text-right text-ink2 tnum">{row.folders}</Table.Cell>
								<Table.Cell class="px-3 py-2.5 text-right text-ink2 tnum">{row.lists}</Table.Cell>
								<Table.Cell class="px-3 py-2.5 text-right text-ink2 tnum">{row.active}</Table.Cell>
								<Table.Cell class="px-5 py-2.5">
									<div class="flex items-center justify-end gap-1">
										{#if confirmArchive === row.space.id}
											<span class="text-[12px] text-ink2">Archive for everyone?</span>
											<Button
												variant="destructive"
												size="sm"
												disabled={busy}
												onclick={() =>
													void act(
														() => api.workspaces.archiveWorkspacesArchive(row.space.id),
														`${row.space.name} archived`
													)}
											>
												Archive
											</Button>
											<Button variant="ghost" size="sm" onclick={() => (confirmArchive = null)}>
												Cancel
											</Button>
										{:else}
											<Button
												variant="ghost"
												size="sm"
												class="opacity-0 group-hover/row:opacity-100 focus-visible:opacity-100"
												disabled={row.space.isTeam}
												title={row.space.isTeam ? 'The team space cannot be archived' : undefined}
												onclick={() => (confirmArchive = row.space.id)}
											>
												<ArchiveIcon /> Archive
											</Button>
											<Button
												variant="outline"
												size="sm"
												onclick={() => void goto(`?space=${row.space.id}`)}
											>
												Manage <ChevronRightIcon />
											</Button>
										{/if}
									</div>
								</Table.Cell>
							</Table.Row>
						{:else}
							<Table.Row>
								<Table.Cell colspan={5} class="px-5 py-10 text-center text-ink3">
									<FolderIcon class="mx-auto mb-2 size-6" />
									No spaces yet. Create the first one.
								</Table.Cell>
							</Table.Row>
						{/each}
					</Table.Body>
				</Table.Root>
			</div>
		</SettingsCard>

		{#if data.archivedSpaces.length > 0}
			<SettingsCard
				title="Archived spaces"
				description="Hidden from everyone. Restoring brings back every list, sprint and doc."
			>
				<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
					{#each data.archivedSpaces as space (space.id)}
						<li class="flex items-center gap-2.5 px-3 py-2 text-[13px]">
							<WorkspaceTile name={space.name} color={colorFor(space.id)} size="sm" />
							<span class="flex-1 text-ink">{space.name}</span>
							<Button
								variant="ghost"
								size="sm"
								disabled={busy}
								onclick={() =>
									void act(
										() => api.workspaces.restoreWorkspacesRestore(space.id),
										`${space.name} restored`
									)}
							>
								<ArchiveRestoreIcon /> Restore
							</Button>
						</li>
					{/each}
				</ul>
			</SettingsCard>
		{/if}
	</SettingsPage>

	<NewSpaceDialog
		bind:open={creating}
		people={data.people}
		{takenKeys}
		onCreated={async (id) => {
			await reloadAll();
			await goto(`?space=${id}`);
		}}
	/>
{:else}
	<SettingsPage
		title={data.space.name}
		description="Details, schedule, features, people, tags and archived items of this space."
	>
		{#snippet actions()}
			<Button variant="ghost" size="sm" onclick={() => void goto('?')}>
				<ChevronLeftIcon /> All spaces
			</Button>
		{/snippet}
		{#key data.space.id}
			<SpaceDetails
				id={data.space.id}
				name={data.space.name}
				description={data.space.description}
				timeZone={data.space.timeZone}
				points={data.space.points}
				showPoints={!data.space.isTeam}
				onSaved={reloadAll}
			/>
			{#if data.space.planning !== null}
				<TeamPlanningSettings
					spaceId={data.space.id}
					planningGroupId={data.space.planning.groupId}
					members={data.space.planning.members}
				/>
			{/if}
			<SettingsCard
				title="Statuses and custom fields"
				description="The workflow and extra task columns of every list in this space, managed in one place."
			>
				{#snippet aside()}
					<Button
						variant="outline"
						size="sm"
						href={resolve('/(protected)/spaces/[spaceId]/settings', { spaceId: data.space.id })}
					>
						<Settings2Icon /> Open statuses and fields
					</Button>
				{/snippet}
				<p class="text-[13px] text-ink3">
					Add a status or field once and every list in {data.space.name} gets it. New lists start with
					the space's statuses.
				</p>
			</SettingsCard>
			<SpaceFeatures id={data.space.id} features={data.space.features} />
			<SpaceMembers
				id={data.space.id}
				members={data.space.members}
				candidates={data.space.candidates}
				myId={user.me?.id ?? null}
				onSaved={reload}
			/>
			<TagManager spaceId={data.space.id} tags={data.space.tags} onChanged={reload} />
			<ArchivedItems
				lists={data.space.archivedLists}
				folders={data.space.archivedFolders}
				onRestored={reloadAll}
			/>
		{/key}
	</SettingsPage>
{/if}
