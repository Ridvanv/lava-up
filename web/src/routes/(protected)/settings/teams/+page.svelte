<script lang="ts">
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import UsersRoundIcon from '@lucide/svelte/icons/users-round';
	import type { TeamResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';
	import { invalidate } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import TeamBadge from '#lib/features/teams/TeamBadge.svelte';
	import TeamSheet from '#lib/features/teams/TeamSheet.svelte';
	import { bySpace, toggleAccess } from '#lib/features/teams/team-access.js';
	import { peopleCount } from '#lib/features/teams/teams.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();
	const reload = () => invalidate('settings:teams');

	let access = $derived<Record<string, string[]>>(
		Object.fromEntries(Object.entries(data.access).map(([key, ids]) => [key, [...ids]]))
	);
	let sheetOpen = $state(false);
	let editing = $state<TeamResponse | null>(null);
	let pending = $state<string | null>(null);

	const spaces = $derived(bySpace(data.lists));
	const listsOf = (teamId: string) =>
		Object.values(access).filter((ids) => ids.includes(teamId)).length;

	async function setAccess(listId: string, team: TeamResponse, on: boolean): Promise<void> {
		const before = access;
		const cell = `${listId}:${team.id}`;

		access = toggleAccess(access, listId, team.id, on);
		pending = cell;
		try {
			if (on) await api.groups.addTeam(listId, team.id);
			else await api.groups.removeTeam(listId, team.id);
		} catch (error) {
			access = before;
			toast.error(describeApiError(error, 'Could not change the access.'));
		} finally {
			pending = null;
		}
	}

	function open(team: TeamResponse | null): void {
		editing = team;
		sheetOpen = true;
	}
</script>

<SettingsPage
	title="Teams"
	description="Teams give groups of people access to lists in one step: everyone in a team can open the lists the team is added to. People and Teams in the sidebar is the directory; this is where access is managed."
>
	{#snippet actions()}
		<Button onclick={() => open(null)}><PlusIcon /> New team</Button>
	{/snippet}

	<SettingsCard title="Teams" description="Who is in each team and how many lists it can open.">
		<ul class="-mx-5 -my-4 divide-y divide-line2">
			{#each data.teams as team (team.id)}
				<li class="flex items-center gap-3 px-5 py-2.5 text-[13px]">
					<TeamBadge name={team.name} color={team.color} />
					<div class="min-w-0 flex-1">
						<p class="truncate font-medium text-ink">{team.name}</p>
						<p class="truncate text-[12px] text-ink3">
							{team.description ?? peopleCount(team.members.length)}
						</p>
					</div>
					<span class="w-24 text-right text-ink2 tnum">{peopleCount(team.members.length)}</span>
					<span class="w-20 text-right text-ink2 tnum">
						{listsOf(team.id)} list{listsOf(team.id) === 1 ? '' : 's'}
					</span>
					<Button variant="ghost" size="sm" onclick={() => open(team)}>
						<PencilIcon /> Edit
					</Button>
				</li>
			{:else}
				<li class="px-5 py-10 text-center text-[13px] text-ink3">
					<UsersRoundIcon class="mx-auto mb-2 size-6" />
					No teams yet. Create one to give a group of people access to lists together.
				</li>
			{/each}
		</ul>
	</SettingsCard>

	{#if data.teams.length > 0 && data.lists.length > 0}
		<SettingsCard
			title="List access"
			description="Tick a box to let a team open that list. Members added this way can be assigned and see the list's sprints and docs."
		>
			<div class="-mx-5 -my-4">
				<Table.Root class="text-[13px]">
					<Table.Header class="sticky top-0 bg-panel">
						<Table.Row class="border-b border-line2">
							<Table.Head
								class="min-w-[220px] px-5 py-2.5 text-left text-[11.5px] font-medium text-ink3"
							>
								List
							</Table.Head>
							{#each data.teams as team (team.id)}
								<Table.Head
									class="w-[104px] min-w-[104px] px-2 py-2.5 text-center align-bottom text-[11.5px] font-medium text-ink2"
								>
									<span class="flex flex-col items-center gap-1">
										<TeamBadge name={team.name} color={team.color} />
										<span class="max-w-[90px] truncate">{team.name}</span>
									</span>
								</Table.Head>
							{/each}
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each spaces as space (space.spaceId)}
							<Table.Row class="bg-card2/40">
								<Table.Head
									colspan={data.teams.length + 1}
									class="px-5 py-1.5 text-left text-[11px] font-semibold tracking-wide text-ink3 uppercase"
								>
									{space.spaceName}
								</Table.Head>
							</Table.Row>
							{#each space.lists as list (list.id)}
								<Table.Row class="border-b border-line2 hover:bg-hover/30">
									<Table.Cell class="px-5 py-2">
										<span class="text-ink">{list.name}</span>
										<span class="ml-1 text-[12px] text-ink3">{list.key}</span>
									</Table.Cell>
									{#each data.teams as team (team.id)}
										{@const on = (access[list.id] ?? []).includes(team.id)}
										<!-- The cell keeps its right padding so each box sits centred under its team. -->
										<Table.Cell class="w-[104px] px-2 py-2 [&:has([role=checkbox])]:pr-2">
											<div class="flex items-center justify-center">
												<Checkbox
													checked={on}
													disabled={pending === `${list.id}:${team.id}` ||
														!user.can('groups.manage')}
													aria-label={`${team.name} can open ${list.name}`}
													onCheckedChange={(next: boolean) => void setAccess(list.id, team, next)}
												/>
											</div>
										</Table.Cell>
									{/each}
								</Table.Row>
							{/each}
						{/each}
					</Table.Body>
				</Table.Root>
			</div>
		</SettingsCard>
	{/if}
</SettingsPage>

<TeamSheet
	bind:open={sheetOpen}
	team={editing}
	people={data.people}
	canManage={user.can('groups.manage')}
	onSaved={(team: TeamResponse) => {
		editing = team;
		void reload();
	}}
	onDeleted={() => {
		sheetOpen = false;
		void reload();
	}}
/>
