<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import SearchIcon from '@lucide/svelte/icons/search';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import XIcon from '@lucide/svelte/icons/x';
	import type { TeamResponse, UserResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import TeamBadge from './TeamBadge.svelte';
	import { TEAM_COLORS, peopleCount } from './teams';

	// Creates a team (team = null) or edits one: name, colour, description and its people. People
	// changes on an existing team save at once; they also reach every list the team is on.
	type Props = {
		open: boolean;
		team: TeamResponse | null;
		/** Everyone who can be put in a team (not deactivated). */
		people: readonly UserResponse[];
		canManage: boolean;
		onSaved: (team: TeamResponse) => void;
		onDeleted: (id: string) => void;
	};
	let { open = $bindable(false), team, people, canManage, onSaved, onDeleted }: Props = $props();

	const app = getAppProvider();

	let name = $state('');
	let color = $state<string>(TEAM_COLORS[0]);
	let description = $state('');
	/** The people of a new team (an existing team's come from `team.members`). */
	let pickedIds = $state<string[]>([]);
	let query = $state('');
	let saving = $state(false);
	let busyUserId = $state<string | null>(null);
	let confirmingDelete = $state(false);

	// Each opening (or switch to another team) starts from the team, or blank. Saving people
	// replaces `team`, so only its id is tracked: half-typed fields stay.
	const teamId = $derived(team?.id ?? null);
	$effect(() => {
		if (!open) return;
		reset(teamId);
	});

	function reset(id: string | null): void {
		untrack(() => {
			const current = id === null ? null : team;

			name = current?.name ?? '';
			color = current?.color ?? TEAM_COLORS[0];
			description = current?.description ?? '';
			pickedIds = [];
			query = '';
			confirmingDelete = false;
		});
	}

	const memberIds = $derived(
		new Set(team === null ? pickedIds : team.members.map((member) => member.user_id))
	);
	type Person = { id: string; display_name: string; email: string };
	const members = $derived<Person[]>(
		team === null
			? people.filter((person) => memberIds.has(person.id))
			: team.members.map((member) => ({
					id: member.user_id,
					display_name: member.display_name,
					email: member.email
				}))
	);
	const candidates = $derived.by(() => {
		const search = query.trim().toLowerCase();

		return people
			.filter(
				(person) =>
					!memberIds.has(person.id) &&
					(search === '' ||
						person.display_name.toLowerCase().includes(search) ||
						person.email.toLowerCase().includes(search))
			)
			.slice(0, 8);
	});
	const dirty = $derived(
		team !== null &&
			(name.trim() !== team.name ||
				color !== team.color ||
				description.trim() !== (team.description ?? ''))
	);
	const nameValid = $derived(name.trim().length > 0 && name.trim().length <= 60);

	async function save(): Promise<void> {
		if (!nameValid) return;
		saving = true;
		try {
			const saved =
				team === null
					? await app.api.teams.create({
							name: name.trim(),
							color,
							description: description.trim() === '' ? null : description.trim(),
							member_ids: pickedIds
						})
					: await app.api.teams.update(team.id, {
							name: name.trim(),
							color,
							description: description.trim()
						});

			toast.success(team === null ? `Team “${saved.name}” created` : 'Team saved');
			onSaved(saved);
			if (team === null) open = false;
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not save the team.'));
		} finally {
			saving = false;
		}
	}

	async function add(person: Person): Promise<void> {
		query = '';
		if (team === null) {
			pickedIds = [...pickedIds, person.id];

			return;
		}
		busyUserId = person.id;
		try {
			onSaved(await app.api.teams.addMember(team.id, person.id));
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not add them to the team.'));
		} finally {
			busyUserId = null;
		}
	}

	async function remove(person: Person): Promise<void> {
		if (team === null) {
			pickedIds = pickedIds.filter((id) => id !== person.id);

			return;
		}
		busyUserId = person.id;
		try {
			onSaved(await app.api.teams.removeMember(team.id, person.id));
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not remove them from the team.'));
		} finally {
			busyUserId = null;
		}
	}

	async function destroy(): Promise<void> {
		if (team === null) return;
		saving = true;
		try {
			await app.api.teams.delete(team.id);
			toast.success(`Team “${team.name}” deleted`);
			onDeleted(team.id);
			open = false;
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not delete the team.'));
		} finally {
			saving = false;
		}
	}

	const label = 'text-[11px] font-medium tracking-[0.04em] text-ink3 uppercase';
</script>

<Sheet.Root bind:open>
	<Sheet.Content
		side="right"
		class="flex w-[min(520px,100vw)] flex-col gap-0 border-line bg-panel p-0 data-[side=right]:w-[min(520px,100vw)] data-[side=right]:sm:max-w-[520px]"
	>
		<Sheet.Header class="border-b border-line2 px-5 py-4">
			<div class="flex items-center gap-3">
				<TeamBadge name={name === '' ? '?' : name} {color} size="lg" />
				<div class="min-w-0">
					<Sheet.Title class="truncate text-[16px]">
						{team === null ? 'New team' : name.trim() || team.name}
					</Sheet.Title>
					<Sheet.Description>
						{team === null
							? 'Group people so you can add them to lists in one go.'
							: `${peopleCount(team.members.length)} · on ${String(team.list_count)} ${team.list_count === 1 ? 'list' : 'lists'}`}
					</Sheet.Description>
				</div>
			</div>
		</Sheet.Header>

		<div class="grid min-h-0 flex-1 content-start gap-5 overflow-y-auto px-5 py-4">
			<label class="grid gap-1.5">
				<span class={label}>Team name</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					bind:value={name}
					autofocus={team === null}
					maxlength={60}
					disabled={!canManage}
					placeholder="e.g. Frontend, Design, Sales"
					class="h-9 rounded-lg border border-line bg-app px-3 text-[13.5px] text-ink outline-none placeholder:text-ink3 focus:border-lava2/60 disabled:opacity-60"
					onkeydown={(event) => {
						if (event.key === 'Enter' && (team === null || dirty)) void save();
					}}
				/>
			</label>

			<fieldset class="grid gap-1.5" disabled={!canManage}>
				<legend class={cn(label, 'mb-1.5')}>Colour</legend>
				<div class="flex flex-wrap gap-2">
					{#each TEAM_COLORS as swatch (swatch)}
						<Button
							variant="ghost"
							class="flex size-7 items-center justify-center rounded-full p-0 ring-offset-2 ring-offset-panel transition-transform hover:scale-110 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none aria-pressed:ring-2 aria-pressed:ring-ink3"
							style={`background: ${swatch}`}
							aria-label={`Colour ${swatch}`}
							aria-pressed={color === swatch}
							onclick={() => (color = swatch)}
						>
							{#if color === swatch}<CheckIcon class="size-3.5 text-white" />{/if}
						</Button>
					{/each}
				</div>
			</fieldset>

			<label class="grid gap-1.5">
				<span class={label}>Description <span class="normal-case">(optional)</span></span>
				<textarea
					bind:value={description}
					rows={2}
					maxlength={500}
					disabled={!canManage}
					placeholder="What does this team work on?"
					class="resize-none rounded-lg border border-line bg-app px-3 py-2 text-[13px] text-ink outline-none placeholder:text-ink3 focus:border-lava2/60 disabled:opacity-60"
				></textarea>
			</label>

			<section aria-label="People in this team" class="grid gap-1.5">
				<h3 class={label}>People · {members.length}</h3>
				{#if canManage}
					<div class="relative">
						<label
							class="flex h-9 items-center gap-2 rounded-lg border border-line bg-app px-3 text-ink3 focus-within:border-lava2/60"
						>
							<SearchIcon class="size-3.5 shrink-0" />
							<span class="sr-only">Add people</span>
							<input
								bind:value={query}
								placeholder="Add people by name or email…"
								class="w-full bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
								onkeydown={(event) => {
									const first = candidates[0];

									if (event.key === 'Enter' && query.trim() !== '' && first !== undefined) {
										event.preventDefault();
										void add(first);
									}
								}}
							/>
						</label>
						{#if query.trim() !== ''}
							<div
								class="absolute inset-x-0 top-10 z-10 grid gap-0.5 rounded-lg border border-line bg-panel p-1 shadow-lg"
							>
								{#each candidates as person (person.id)}
									<Button
										variant="ghost"
										class="flex h-9 items-center justify-start gap-2.5 rounded-md px-2 text-left font-normal hover:bg-hover disabled:opacity-50"
										disabled={busyUserId !== null}
										onclick={() => void add(person)}
									>
										<UserAvatar userId={person.id} name={person.display_name} size="sm" />
										<span class="truncate text-[13px] text-ink">{person.display_name}</span>
										<span class="ml-auto truncate text-[11.5px] text-ink3">{person.email}</span>
									</Button>
								{:else}
									<p class="px-2 py-2 text-[12px] text-ink3">No people match.</p>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
				<div class="grid gap-0.5">
					{#each members as person (person.id)}
						<div class="group/row flex h-11 items-center gap-2.5 rounded-md px-1.5 hover:bg-hover">
							<UserAvatar userId={person.id} name={person.display_name} />
							<div class="min-w-0 flex-1">
								<div class="truncate text-[13px] text-ink">{person.display_name}</div>
								<div class="truncate text-[11.5px] text-ink3">{person.email}</div>
							</div>
							{#if canManage}
								<Button
									variant="ghost"
									size="icon-sm"
									class="text-ink3 opacity-0 group-hover/row:opacity-100 hover:text-ink focus-visible:opacity-100"
									aria-label={`Remove ${person.display_name} from the team`}
									disabled={busyUserId !== null}
									onclick={() => void remove(person)}
								>
									<XIcon />
								</Button>
							{/if}
						</div>
					{:else}
						<p
							class="rounded-lg border border-dashed border-line px-3 py-5 text-center text-[12.5px] text-ink3"
						>
							No one in this team yet.
						</p>
					{/each}
				</div>
			</section>
		</div>

		{#if canManage}
			<Sheet.Footer class="flex-row items-center gap-2 border-t border-line2 px-5 py-3">
				{#if team !== null}
					{#if confirmingDelete}
						<span class="text-[12px] text-ink3">Its people leave the team's lists.</span>
						<Button variant="ghost" size="sm" onclick={() => (confirmingDelete = false)}>
							Cancel
						</Button>
						<Button
							variant="destructive"
							size="sm"
							disabled={saving}
							onclick={() => void destroy()}
						>
							Delete
						</Button>
					{:else}
						<Button
							variant="ghost"
							size="sm"
							class="text-ink3 hover:text-bad"
							onclick={() => (confirmingDelete = true)}
						>
							<Trash2Icon /> Delete team
						</Button>
					{/if}
				{/if}
				<div class="ml-auto flex items-center gap-2">
					<Button variant="ghost" size="sm" onclick={() => (open = false)}>
						{team === null ? 'Cancel' : 'Close'}
					</Button>
					{#if team === null || dirty}
						<Button size="sm" disabled={!nameValid || saving} onclick={() => void save()}>
							{team === null ? 'Create team' : 'Save changes'}
						</Button>
					{/if}
				</div>
			</Sheet.Footer>
		{/if}
	</Sheet.Content>
</Sheet.Root>
