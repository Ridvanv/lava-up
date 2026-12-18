<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import FolderPlusIcon from '@lucide/svelte/icons/folder-plus';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import RocketIcon from '@lucide/svelte/icons/rocket';
	import UserRoundIcon from '@lucide/svelte/icons/user-round';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { PlanningItemResponse, PrepListResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { listNameError, suggestListKey } from '#lib/features/lists/create-list.js';
	import {
		validateSprintDraft,
		type SprintDraftErrors
	} from '#lib/features/sprints/create-sprint.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { todayIso } from '#lib/features/sprints/sprint-list.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { projectOptions, spaceKeys, sprintDatesFor } from '../plan-sprint';
	import type { PlanningState } from '../planning-state.svelte';
	import { CHIP } from '#lib/features/tasks/create/chip-classes.js';
	import DateChip from '#lib/features/tasks/create/DateChip.svelte';

	/**
	 * Two ways in, one form:
	 * - **Plan** (`item` set): puts prep work in a project as a sprint, planned but not started.
	 *   The project is an existing list or a new one.
	 * - **New project** (`item` null): creates a list in a space, optionally with its first sprint
	 *   (which then shows up in the planning by itself).
	 */
	type Props = {
		open: boolean;
		item: PlanningItemResponse | null;
		spaces: readonly SpaceNode[];
		planning: PlanningState;
	};
	let { open = $bindable(false), item, spaces, planning }: Props = $props();

	const NEW = 'new';
	const app = getAppProvider();
	const user = getUserProvider();
	const bare =
		'w-full bg-transparent text-ink outline-none placeholder:text-ink3 aria-invalid:placeholder:text-bad';

	const projects = $derived(projectOptions(spaces));
	const ownSpaces = $derived(spaces.filter((space) => !space.isTeam));
	const planMode = $derived(item !== null);

	let projectId = $state('');
	let spaceId = $state('');
	let projectName = $state('');
	let withSprint = $state(true);
	let name = $state('');
	let goal = $state('');
	let startDate = $state('');
	let endDate = $state('');
	let leadId = $state('');
	let leads = $state<{ user_id: string; display_name: string }[]>([]);
	let errors = $state<SprintDraftErrors & { project?: string; space?: string }>({});
	let busy = $state(false);
	let prepLists = $state<PrepListResponse[]>([]);
	/** The new project's default prep list ('' for none). */
	let prepListId = $state('');
	let titleInput = $state<HTMLInputElement | null>(null);

	const creatingProject = $derived(!planMode || projectId === NEW);
	const sprintNeeded = $derived(planMode || withSprint);
	const project = $derived(projects.find((option) => option.id === projectId));
	const space = $derived(ownSpaces.find((option) => option.id === spaceId));

	$effect(() => {
		if (!open) return;
		const dates = sprintDatesFor(item?.planned_month ?? null, todayIso());

		projectId = item === null ? NEW : '';
		spaceId = ownSpaces[0]?.id ?? '';
		projectName = '';
		withSprint = true;
		name = item?.task.title ?? '';
		goal = item?.task.description ?? '';
		startDate = item?.task.start_date ?? dates.startDate;
		endDate = item?.task.due_date ?? dates.endDate;
		errors = {};
		prepListId = '';
		if (item === null) void loadPrepLists();
	});

	async function loadPrepLists(): Promise<void> {
		try {
			prepLists = await app.api.prepLists.list();
		} catch {
			prepLists = []; // the project is created without a default list
		}
	}

	// The lead must be in the project: its members for an existing one; anyone from the team for
	// a new one (they are added to it).
	$effect(() => {
		if (!open) return;
		if (creatingProject) {
			leads = planning.members.map((member) => ({
				user_id: member.user_id,
				display_name: member.display_name
			}));
			leadId = user.me?.id ?? leads[0]?.user_id ?? '';
		} else if (projectId !== '') void loadLeads(projectId);
	});

	async function loadLeads(id: string): Promise<void> {
		leads = [];
		try {
			const page = await app.api.groups.listGroupsMembers(id, { limit: 100 });
			const active = page.items
				.filter((member) => member.status === 'active')
				.sort((left, right) => left.display_name.localeCompare(right.display_name));

			leads = active;
			leadId =
				(active.find((member) => member.user_id === user.me?.id) ?? active[0])?.user_id ?? '';
		} catch (error) {
			toast.error(describeApiError(error, 'Could not load the people of this project.'));
		}
	}

	function check(): boolean {
		const next: typeof errors = {};

		if (planMode && projectId === '') next.project = 'Pick a project.';
		if (creatingProject) {
			if (space === undefined) next.space = 'Pick a space.';
			const problem = listNameError(projectName);

			if (problem !== null) next.project = problem;
		}
		if (sprintNeeded)
			Object.assign(next, validateSprintDraft({ name, goal, startDate, endDate, leadId }));
		errors = next;
		if (next.project !== undefined && !planMode) titleInput?.focus();

		return Object.keys(next).length === 0;
	}

	/** Creates the new project, with the lead in it. Returns its id. */
	async function createProject(target: SpaceNode): Promise<string> {
		const group = await app.api.groups.create(target.id, {
			name: projectName.trim(),
			key: suggestListKey(projectName, spaceKeys(target)),
			folder_id: null
		});

		if (sprintNeeded) {
			const members = await app.api.groups.listGroupsMembers(group.id, { limit: 100 });

			if (!members.items.some((member) => member.user_id === leadId))
				await app.api.groups.add(group.id, leadId);
		}

		const prep = prepLists.find((list) => list.id === prepListId);

		if (prep !== undefined)
			await app.api.prepLists.update(prep.id, { project_ids: [...prep.project_ids, group.id] });

		return group.id;
	}

	async function submit(): Promise<void> {
		if (!check()) return;
		busy = true;
		try {
			const groupId =
				creatingProject && space !== undefined ? await createProject(space) : (project?.id ?? '');
			const sprint = {
				name: name.trim(),
				goal: goal.trim() === '' ? null : goal.trim(),
				start_date: startDate,
				end_date: endDate,
				lead_id: leadId
			};

			if (item !== null) {
				await app.api.workspaces.planSprint(item.task.id, { group_id: groupId, ...sprint });
				toast.success(`${sprint.name} is planned`);
			} else if (withSprint) {
				await app.api.sprints.create(groupId, sprint);
				toast.success(`${projectName.trim()} created with ${sprint.name}`);
			} else toast.success(`${projectName.trim()} created`);
			open = false;
			await refreshAll(); // the sidebar and the planning pick up the project and sprint
		} catch (error) {
			toast.error(
				describeApiError(
					error,
					planMode ? 'Could not plan the sprint.' : 'Could not create the project.'
				)
			);
		} finally {
			busy = false;
		}
	}

	const prepList = $derived(prepLists.find((list) => list.id === prepListId) ?? null);
	const lead = $derived(leads.find((person) => person.user_id === leadId) ?? null);
</script>

{#snippet error(message: string | undefined)}
	{#if message !== undefined}<p class="text-[12px] text-bad">{message}</p>{/if}
{/snippet}

{#snippet sprintChips()}
	<div class="flex flex-wrap items-center gap-1.5">
		<DateChip
			label="Start date"
			value={startDate === '' ? null : startDate}
			invalid={errors.startDate !== undefined}
			onChange={(value: string | null) => (startDate = value ?? '')}
		/>
		<span class="text-ink3" aria-hidden="true">→</span>
		<DateChip
			label="End date"
			value={endDate === '' ? null : endDate}
			invalid={errors.endDate !== undefined}
			onChange={(value: string | null) => (endDate = value ?? '')}
		/>
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				class={cn(CHIP, lead !== null && 'text-ink', errors.leadId !== undefined && 'border-bad')}
				disabled={leads.length === 0}
				aria-label={lead === null ? 'Lead' : `Lead: ${lead.display_name}`}
			>
				{#if lead === null}
					<UserRoundIcon class="size-3.5" />
					{leads.length === 0 ? 'Pick a project first' : 'Lead'}
				{:else}
					<UserAvatar userId={lead.user_id} name={lead.display_name} size="xs" />
					{lead.display_name}
				{/if}
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="max-h-72 w-60 overflow-y-auto">
				<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
					Sprint lead
				</DropdownMenu.Label>
				{#each leads as person (person.user_id)}
					<DropdownMenu.Item onSelect={() => (leadId = person.user_id)}>
						<UserAvatar userId={person.user_id} name={person.display_name} size="xs" />
						<span class="min-w-0 flex-1 truncate">{person.display_name}</span>
						{#if person.user_id === leadId}<CheckIcon class="size-3.5 text-lava2" />{/if}
					</DropdownMenu.Item>
				{/each}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	</div>
	{@render error(errors.startDate ?? errors.endDate ?? errors.leadId)}
{/snippet}

{#snippet spaceChip()}
	<DropdownMenu.Root>
		<DropdownMenu.Trigger
			class={cn(CHIP, 'text-ink', errors.space !== undefined && 'border-bad')}
			aria-label={`Space: ${space?.name ?? 'none'}`}
		>
			<LayersIcon class="size-3.5 text-ink3" />
			{space?.name ?? 'Pick a space'}
			<ChevronDownIcon class="size-3.5 text-ink3" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="max-h-72 w-56 overflow-y-auto">
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Create in
			</DropdownMenu.Label>
			{#each ownSpaces as option (option.id)}
				<DropdownMenu.Item onSelect={() => (spaceId = option.id)}>
					<LayersIcon class="size-3.5 text-ink3" />{option.name}
					{#if option.id === spaceId}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
				</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
{/snippet}

<Dialog.Root bind:open>
	<Dialog.Content
		class="max-h-[90vh] gap-0 overflow-hidden border-line p-0 sm:max-w-[640px]"
		onOpenAutoFocus={(event: Event) => {
			event.preventDefault();
			titleInput?.focus();
		}}
		onkeydown={(event: KeyboardEvent) => {
			if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
				event.preventDefault();
				void submit();
			}
		}}
	>
		<Dialog.Title class="sr-only">
			{planMode ? `Plan ${item?.task.title ?? ''}` : 'New project'}
		</Dialog.Title>
		<Dialog.Description class="sr-only">
			{planMode
				? 'Put this work in a project as a sprint, planned but not started. Cmd+Enter plans it.'
				: 'Create a project in a space, optionally with its first sprint. Cmd+Enter creates it.'}
		</Dialog.Description>

		<form
			class="flex min-h-0 flex-col"
			onsubmit={(event) => {
				event.preventDefault();
				void submit();
			}}
		>
			<div class="flex items-center gap-2 border-b border-line2 px-5 py-2.5 pr-12">
				{#if planMode}
					<span
						class="inline-flex h-6 items-center gap-1.5 rounded-md bg-lava/12 px-2 text-[12px] font-medium text-lava2"
					>
						<RocketIcon class="size-3.5" /> Plan sprint
					</span>
					<span class="text-[12.5px] text-ink3">into</span>
					<DropdownMenu.Root>
						<DropdownMenu.Trigger
							class={cn(
								CHIP,
								'text-ink',
								errors.project !== undefined && projectId !== NEW && 'border-bad'
							)}
							aria-label={`Project: ${project?.name ?? 'none'}`}
						>
							{#if projectId === NEW}
								<FolderPlusIcon class="size-3.5 text-ink3" /> New project
							{:else}
								<FolderIcon class="size-3.5 text-ink3" />{project?.name ?? 'Pick a project'}
							{/if}
							<ChevronDownIcon class="size-3.5 text-ink3" />
						</DropdownMenu.Trigger>
						<DropdownMenu.Content align="start" class="max-h-80 w-72 overflow-y-auto">
							<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
								Project
							</DropdownMenu.Label>
							{#each projects as option (option.id)}
								<DropdownMenu.Item onSelect={() => (projectId = option.id)}>
									<FolderIcon class="size-3.5 text-ink3" />
									<span class="min-w-0 flex-1 truncate">{option.name}</span>
									{#if option.id === projectId}
										<CheckIcon class="size-3.5 text-lava2" />
									{:else}
										<span class="truncate text-[11.5px] text-ink3">{option.where}</span>
									{/if}
								</DropdownMenu.Item>
							{/each}
							<DropdownMenu.Separator />
							<DropdownMenu.Item onSelect={() => (projectId = NEW)}>
								<FolderPlusIcon class="size-3.5 text-ink3" /> New project…
							</DropdownMenu.Item>
						</DropdownMenu.Content>
					</DropdownMenu.Root>
				{:else}
					<span
						class="inline-flex h-6 items-center gap-1.5 rounded-md bg-lava/12 px-2 text-[12px] font-medium text-lava2"
					>
						<FolderPlusIcon class="size-3.5" /> Project
					</span>
					<span class="text-[12.5px] text-ink3">in</span>
					{@render spaceChip()}
				{/if}
			</div>

			<div class="min-h-0 overflow-y-auto">
				{#if planMode}
					{#if projectId !== NEW && errors.project !== undefined}<div class="px-5 pt-2">
							{@render error(errors.project)}
						</div>{/if}
					{#if projectId === NEW}
						<div class="mx-5 mt-4 grid gap-2 rounded-lg border border-line2 bg-card2/40 p-3">
							<div class="flex flex-wrap items-center gap-2">
								{@render spaceChip()}
								<input
									bind:value={projectName}
									placeholder="New project name"
									aria-label="New project name"
									aria-invalid={errors.project !== undefined}
									maxlength={100}
									class={cn(bare, 'h-7 min-w-40 flex-1 text-[13.5px] font-medium')}
								/>
							</div>
							{@render error(errors.space ?? errors.project)}
						</div>
					{/if}
					<div class="grid gap-1 px-5 pt-4">
						<input
							bind:this={titleInput}
							bind:value={name}
							placeholder="Sprint name"
							aria-label="Sprint name"
							aria-invalid={errors.name !== undefined}
							maxlength={100}
							class={cn(bare, 'h-10 text-[22px] font-semibold')}
						/>
						{@render error(errors.name)}
						<textarea
							bind:value={goal}
							rows={3}
							placeholder="Sprint goal (optional)"
							aria-label="Sprint goal"
							class={cn(bare, 'min-h-20 resize-none py-2 text-[13.5px] leading-relaxed')}
						></textarea>
						{@render error(errors.goal)}
					</div>
					<div class="border-t border-line2 px-5 py-3">{@render sprintChips()}</div>
				{:else}
					<div class="grid gap-1 px-5 pt-4">
						<input
							bind:this={titleInput}
							bind:value={projectName}
							placeholder="Project name"
							aria-label="Project name"
							aria-invalid={errors.project !== undefined}
							maxlength={100}
							class={cn(bare, 'h-10 text-[22px] font-semibold')}
						/>
						{@render error(errors.space ?? errors.project)}
					</div>
					<div class="flex flex-wrap items-center gap-1.5 px-5 pt-2 pb-4">
						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, prepList !== null && 'text-ink')}
								aria-label={`Default prep list: ${prepList?.name ?? 'none'}`}
							>
								<ListChecksIcon class="size-3.5" />
								{prepList === null ? 'Default prep list' : prepList.name}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="max-h-72 w-64 overflow-y-auto">
								<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
									New sprints start with
								</DropdownMenu.Label>
								{#each prepLists as option (option.id)}
									<DropdownMenu.Item onSelect={() => (prepListId = option.id)}>
										<ListChecksIcon class="size-3.5 text-ink3" />
										<span class="min-w-0 flex-1 truncate">{option.name}</span>
										<span class="text-[11px] text-ink3 tnum">{option.steps.length} steps</span>
										{#if option.id === prepListId}<CheckIcon class="size-3.5 text-lava2" />{/if}
									</DropdownMenu.Item>
								{:else}
									<p class="px-2 py-1.5 text-[12.5px] text-ink3">No prep lists yet.</p>
								{/each}
								{#if prepListId !== ''}
									<DropdownMenu.Separator />
									<DropdownMenu.Item onSelect={() => (prepListId = '')}>
										No default
									</DropdownMenu.Item>
								{/if}
							</DropdownMenu.Content>
						</DropdownMenu.Root>
					</div>

					<section class="border-t border-line2 px-5 py-4">
						<label class="flex items-center gap-2.5 text-[13px] font-medium text-ink">
							<Switch bind:checked={withSprint} aria-label="Also plan its first sprint" />
							<CalendarIcon class="size-4 text-ink3" /> Also plan its first sprint
						</label>
						{#if withSprint}
							<div class="mt-3 grid gap-2 rounded-lg border border-line2 bg-card2/40 p-3">
								<input
									bind:value={name}
									placeholder="Sprint name, e.g. Sprint 1"
									aria-label="Sprint name"
									aria-invalid={errors.name !== undefined}
									maxlength={100}
									class={cn(bare, 'h-8 text-[15px] font-semibold')}
								/>
								{@render error(errors.name)}
								<textarea
									bind:value={goal}
									rows={2}
									placeholder="Sprint goal (optional)"
									aria-label="Sprint goal"
									class={cn(bare, 'resize-none text-[13px] leading-relaxed')}></textarea>
								{@render sprintChips()}
							</div>
						{/if}
					</section>
				{/if}
			</div>

			<div class="flex items-center gap-2 border-t border-line2 bg-panel/60 px-5 py-3">
				<span class="text-[12px] text-ink3">
					{planMode
						? 'Planned, not started: start it from the sprint.'
						: 'The project appears in the sidebar.'}
				</span>
				<Button variant="ghost" size="sm" class="ml-auto" onclick={() => (open = false)}>
					Cancel
				</Button>
				<Button type="submit" size="sm" disabled={busy}>
					{#if busy}<Spinner />{/if}
					{planMode ? 'Plan sprint' : 'Create project'}
					<kbd class="ml-1 rounded bg-white/15 px-1 font-sans text-[10.5px]">⌘↵</kbd>
				</Button>
			</div>
		</form>
	</Dialog.Content>
</Dialog.Root>
