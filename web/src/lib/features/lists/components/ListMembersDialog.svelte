<script lang="ts">
	import { SkeletonRows } from '#lib/components/custom/skeleton-rows/index.js';
	import { paginate } from '@lavaup/sdk';
	import type {
		GroupMemberResponse,
		TeamResponse,
		WorkspaceMemberResponse
	} from '@lavaup/sdk/rest';
	import ArrowUpRightIcon from '@lucide/svelte/icons/arrow-up-right';
	import SearchIcon from '@lucide/svelte/icons/search';
	import UserXIcon from '@lucide/svelte/icons/user-x';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import { AvatarStack, UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import TeamBadge from '#lib/features/teams/TeamBadge.svelte';
	import { filterTeams, peopleCount } from '#lib/features/teams/teams.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	// People of a list (`/groups/{id}/members`): only they can be assigned to its tasks. People are
	// added one by one or as a whole team; a team stays linked, so whoever joins or leaves the team
	// later joins or leaves the list too. Only active members of the space can be in its lists.
	type Props = { open: boolean; groupId: string; workspaceId: string; listName: string };
	let { open = $bindable(false), groupId, workspaceId, listName }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const canManage = $derived(user.can('groups.manage'));

	let inList = $state<GroupMemberResponse[]>([]);
	let listTeams = $state<TeamResponse[]>([]);
	let allTeams = $state<TeamResponse[]>([]);
	let workspacePeople = $state<WorkspaceMemberResponse[]>([]);
	let query = $state('');
	let loading = $state(false);
	let busy = $state<string | null>(null);
	/** The person or team whose removal waits for a second click. */
	let confirming = $state<string | null>(null);

	const search = $derived(query.trim().toLowerCase());
	const spaceIds = $derived(
		new Set(
			workspacePeople.filter((person) => person.status === 'active').map((person) => person.user_id)
		)
	);
	const teamById = $derived(new Map(allTeams.map((team) => [team.id, team])));
	const addablePeople = $derived.by(() => {
		const inListIds = new Set(inList.map((member) => member.user_id));

		return workspacePeople
			.filter(
				(person) =>
					person.status === 'active' &&
					!inListIds.has(person.user_id) &&
					(search === '' ||
						person.display_name.toLowerCase().includes(search) ||
						person.email.toLowerCase().includes(search))
			)
			.slice(0, 6);
	});
	const addableTeams = $derived.by(() => {
		const onList = new Set(listTeams.map((team) => team.id));

		return filterTeams(allTeams, query)
			.filter((team) => !onList.has(team.id))
			.slice(0, 5);
	});
	const sortedMembers = $derived(
		[...inList].sort((left, right) => left.display_name.localeCompare(right.display_name))
	);

	// Each opening loads everything fresh.
	$effect(() => {
		if (!open) return;

		query = '';
		confirming = null;
		void load();
	});

	async function collect<T>(pages: AsyncGenerator<T, void, undefined>): Promise<T[]> {
		const items: T[] = [];

		for await (const item of pages) items.push(item);

		return items;
	}

	async function load(): Promise<void> {
		loading = true;
		try {
			const [members, people, linked, teams] = await Promise.all([
				collect(
					paginate((cursor) =>
						app.api.groups.listGroupsMembers(groupId, {
							limit: 100,
							...(cursor === undefined ? {} : { cursor })
						})
					)
				),
				collect(
					paginate((cursor) =>
						app.api.workspaces.listWorkspacesMembers(workspaceId, {
							limit: 100,
							...(cursor === undefined ? {} : { cursor })
						})
					)
				),
				app.api.groups.listTeams(groupId),
				app.api.teams.list()
			]);

			inList = members;
			workspacePeople = people;
			listTeams = linked;
			allTeams = teams;
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not load the people of this list.'));
		} finally {
			loading = false;
		}
	}

	/** Runs a change, reloads, and lets open pickers reload their people. */
	async function change(key: string, run: () => Promise<unknown>, done: string, failed: string) {
		busy = key;
		try {
			await run();
			confirming = null;
			query = '';
			toast.success(done);
			await load();
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, failed));
		} finally {
			busy = null;
		}
	}

	function addPerson(person: WorkspaceMemberResponse): void {
		void change(
			person.user_id,
			() => app.api.groups.add(groupId, person.user_id),
			`${person.display_name} added to ${listName}`,
			'Could not add them to the list.'
		);
	}

	function addTeam(team: TeamResponse): void {
		void change(
			team.id,
			() => app.api.groups.addTeam(groupId, team.id),
			`Team ${team.name} added to ${listName}`,
			'Could not add the team.'
		);
	}

	function removePerson(member: GroupMemberResponse): void {
		void change(
			member.user_id,
			() => app.api.groups.remove(groupId, member.user_id),
			member.team_ids.length > 0
				? `${member.display_name} stays in through their team`
				: `${member.display_name} removed from ${listName}`,
			'Could not remove them from the list.'
		);
	}

	function removeTeam(team: TeamResponse): void {
		void change(
			team.id,
			() => app.api.groups.removeTeam(groupId, team.id),
			`Team ${team.name} removed from ${listName}`,
			'Could not remove the team.'
		);
	}

	/** The team's people who are not in this space, and so not in the list. */
	function outside(team: TeamResponse): number {
		return team.members.filter((member) => !spaceIds.has(member.user_id)).length;
	}

	const heading = 'text-[11px] font-medium tracking-[0.04em] text-ink3 uppercase';
	const option =
		'flex h-10 w-full items-center justify-start gap-2.5 rounded-md px-2 text-left font-normal hover:bg-hover focus-visible:bg-hover focus-visible:outline-none disabled:opacity-50';
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="gap-4 border-line sm:max-w-[520px]">
		<Dialog.Header>
			<Dialog.Title>People in {listName}</Dialog.Title>
			<Dialog.Description>
				Only people in this list can be assigned to its tasks. Add people one by one, or a whole
				team.
			</Dialog.Description>
		</Dialog.Header>

		{#if canManage}
			<div class="relative">
				<label
					class="flex h-9 items-center gap-2 rounded-lg border border-lava bg-app px-3 text-ink3"
				>
					<SearchIcon class="size-3.5 shrink-0" />
					<span class="sr-only">Add people or teams</span>
					<input
						bind:value={query}
						placeholder="Add people or teams…"
						class="w-full bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
						onkeydown={(event) => {
							if (event.key === 'Escape' && query !== '') {
								event.preventDefault();
								query = '';
							}
						}}
					/>
				</label>
				{#if search !== ''}
					<div
						class="absolute inset-x-0 top-11 z-20 grid max-h-72 gap-1 overflow-y-auto rounded-lg border border-line bg-panel p-1 shadow-lg"
					>
						{#if addableTeams.length > 0}
							<div class={cn(heading, 'px-2 pt-1.5')}>Teams</div>
							{#each addableTeams as team (team.id)}
								<Button
									variant="ghost"
									class={option}
									disabled={busy !== null}
									onclick={() => addTeam(team)}
								>
									<TeamBadge name={team.name} color={team.color} />
									<span class="truncate text-[13px] text-ink">{team.name}</span>
									<span class="text-[11.5px] text-ink3">{peopleCount(team.members.length)}</span>
									<AvatarStack people={team.members} max={3} size="xs" class="ml-auto" />
								</Button>
							{/each}
						{/if}
						{#if addablePeople.length > 0}
							<div class={cn(heading, 'px-2 pt-1.5')}>People</div>
							{#each addablePeople as person (person.user_id)}
								<Button
									variant="ghost"
									class={option}
									disabled={busy !== null}
									onclick={() => addPerson(person)}
								>
									<UserAvatar userId={person.user_id} name={person.display_name} />
									<span class="truncate text-[13px] text-ink">{person.display_name}</span>
									<span class="ml-auto truncate text-[11.5px] text-ink3">{person.email}</span>
								</Button>
							{/each}
						{/if}
						{#if addableTeams.length === 0 && addablePeople.length === 0}
							<p class="px-2 py-3 text-[12px] text-ink3">
								No one to add matches “{query.trim()}”.
							</p>
						{/if}
					</div>
				{/if}
			</div>
		{/if}

		<div class="grid max-h-[min(60vh,520px)] min-w-0 gap-4 overflow-x-hidden overflow-y-auto pr-1">
			{#if listTeams.length > 0}
				<section aria-label="Teams in this list" class="grid gap-1">
					<h3 class={heading}>Teams · {listTeams.length}</h3>
					{#each listTeams as team (team.id)}
						{@const missing = outside(team)}
						<div
							class="group/row flex items-center gap-2.5 rounded-md px-1.5 py-1.5 hover:bg-hover"
						>
							<TeamBadge name={team.name} color={team.color} />
							<div class="min-w-0 flex-1">
								<div class="truncate text-[13px] font-medium text-ink">{team.name}</div>
								<div class="truncate text-[11.5px] text-ink3">
									{peopleCount(team.members.length)}{missing > 0
										? ` · ${String(missing)} not in this space`
										: ''}
								</div>
							</div>
							{#if confirming === team.id}
								<span class="text-[12px] text-ink3">Its people leave too</span>
								<Button variant="ghost" size="sm" onclick={() => (confirming = null)}>
									Cancel
								</Button>
								<Button
									variant="destructive"
									size="sm"
									disabled={busy !== null}
									onclick={() => removeTeam(team)}
								>
									Remove
								</Button>
							{:else}
								<AvatarStack people={team.members} max={4} size="xs" />
								{#if canManage}
									<Button
										variant="ghost"
										size="icon-sm"
										class="text-ink3 opacity-0 group-hover/row:opacity-100 hover:text-ink focus-visible:opacity-100"
										aria-label={`Remove team ${team.name} from ${listName}`}
										disabled={busy !== null}
										onclick={() => (confirming = team.id)}
									>
										<XIcon />
									</Button>
								{/if}
							{/if}
						</div>
					{/each}
				</section>
			{/if}

			<section aria-label="People in this list" class="grid gap-1">
				<h3 class={heading}>People · {inList.length}</h3>
				{#each sortedMembers as member (member.user_id)}
					{@const via = member.team_ids
						.map((id) => teamById.get(id))
						.filter((team) => team !== undefined)}
					<div class="group/row flex items-center gap-2.5 rounded-md px-1.5 py-1.5 hover:bg-hover">
						<UserAvatar userId={member.user_id} name={member.display_name} />
						<div class="min-w-0 flex-1">
							<div class="truncate text-[13px] text-ink">{member.display_name}</div>
							<div class="truncate text-[11.5px] text-ink3">{member.email}</div>
						</div>
						{#if confirming === member.user_id}
							<span class="text-[12px] text-ink3">Unassign from its tasks?</span>
							<Button variant="ghost" size="sm" onclick={() => (confirming = null)}>Cancel</Button>
							<Button
								variant="destructive"
								size="sm"
								disabled={busy !== null}
								onclick={() => removePerson(member)}
							>
								Remove
							</Button>
						{:else}
							<!-- Team marks only (names on hover), in a fixed slot so every row lines up. -->
							<span
								class="flex w-16 shrink-0 items-center justify-end -space-x-1"
								aria-label={via.length > 0
									? `In this list through ${via.map((team) => team.name).join(', ')}`
									: undefined}
							>
								{#each via as team (team.id)}
									<span title={`In this list through team ${team.name}`} class="flex">
										<TeamBadge
											name={team.name}
											color={team.color}
											size="sm"
											class="ring-2 ring-panel"
										/>
									</span>
								{/each}
							</span>
							<span class="flex size-7 shrink-0 items-center justify-center">
								{#if canManage && member.direct}
									<Button
										variant="ghost"
										size="icon-sm"
										class="text-ink3 opacity-0 group-hover/row:opacity-100 hover:text-ink focus-visible:opacity-100"
										aria-label={`Remove ${member.display_name} from ${listName}`}
										title={via.length > 0
											? 'Remove the direct add; they stay in through their team'
											: 'Remove from list'}
										disabled={busy !== null}
										onclick={() =>
											via.length > 0 ? removePerson(member) : (confirming = member.user_id)}
									>
										<UserXIcon />
									</Button>
								{/if}
							</span>
						{/if}
					</div>
				{:else}
					{#if loading}
						<SkeletonRows rows={3} avatar cells={[56]} />
					{:else}
						<p
							class="rounded-lg border border-dashed border-line px-3 py-5 text-center text-[12.5px] text-ink3"
						>
							Nobody in this list yet. Search above to add people or a team.
						</p>
					{/if}
				{/each}
			</section>
		</div>

		<Dialog.Footer class="items-center sm:justify-between">
			<a
				href="/people"
				class="flex items-center gap-1 text-[12.5px] text-ink2 hover:text-lava2"
				onclick={() => (open = false)}
			>
				Manage teams <ArrowUpRightIcon class="size-3.5" />
			</a>
			<Button variant="ghost" onclick={() => (open = false)}>Done</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
