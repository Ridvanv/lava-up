<script lang="ts">
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { PrepListResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { CHIP } from '#lib/features/tasks/create/chip-classes.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { projectOptions } from '../plan-sprint';

	/**
	 * Prep lists (reusable sprint prep checklists, like ClickUp's checklist templates): a list of
	 * them, and an editor for one — its name, its steps, and the projects whose new sprints start
	 * with it. A project has at most one default list; picking it here moves it from another list.
	 */
	type Props = { open: boolean; spaces: readonly SpaceNode[] };
	let { open = $bindable(false), spaces }: Props = $props();

	type Draft = { id: string | null; name: string; steps: string[]; projectIds: string[] };

	const app = getAppProvider();
	const MAX_STEPS = 30;
	const bare =
		'w-full bg-transparent text-ink outline-none placeholder:text-ink3 aria-invalid:placeholder:text-bad';
	const label = 'text-[11px] font-medium tracking-[0.04em] text-ink3 uppercase';

	const projects = $derived(projectOptions(spaces));

	let lists = $state<PrepListResponse[]>([]);
	let loading = $state(false);
	let draft = $state<Draft | null>(null);
	let newStep = $state('');
	let nameError = $state<string | null>(null);
	let busy = $state(false);
	let confirmDelete = $state(false);

	$effect(() => {
		if (!open) return;
		draft = null;
		void load();
	});

	async function load(): Promise<void> {
		loading = true;
		try {
			lists = await app.api.prepLists.list();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not load the prep lists.'));
		} finally {
			loading = false;
		}
	}

	function edit(list: PrepListResponse | null): void {
		draft =
			list === null
				? { id: null, name: '', steps: [], projectIds: [] }
				: {
						id: list.id,
						name: list.name,
						steps: [...list.steps],
						projectIds: [...list.project_ids]
					};
		newStep = '';
		nameError = null;
		confirmDelete = false;
	}

	function addStep(): void {
		const text = newStep.trim();

		if (draft === null || text === '' || draft.steps.length >= MAX_STEPS) return;
		draft.steps = [...draft.steps, text];
		newStep = '';
	}

	function toggleProject(id: string): void {
		if (draft === null) return;
		draft.projectIds = draft.projectIds.includes(id)
			? draft.projectIds.filter((other) => other !== id)
			: [...draft.projectIds, id];
	}

	/** The list a project uses now, when it is another one than the list being edited. */
	function usedBy(projectId: string): PrepListResponse | undefined {
		return lists.find((list) => list.id !== draft?.id && list.project_ids.includes(projectId));
	}

	async function save(): Promise<void> {
		if (draft === null) return;
		addStep();
		const name = draft.name.trim();
		const body = {
			name,
			steps: draft.steps.map((step) => step.trim()).filter((step) => step !== ''),
			project_ids: draft.projectIds
		};

		nameError = name === '' ? 'Give the list a name.' : null;
		if (nameError !== null) return;
		busy = true;
		try {
			const saved =
				draft.id === null
					? await app.api.prepLists.create(body)
					: await app.api.prepLists.update(draft.id, body);

			toast.success(`${saved.name} saved`);
			await load();
			draft = null;
		} catch (error) {
			const message = describeApiError(error, 'Could not save the prep list.');

			if (/already|exists|conflict/i.test(message)) nameError = 'A list with this name exists.';
			else toast.error(message);
		} finally {
			busy = false;
		}
	}

	async function remove(): Promise<void> {
		if (draft?.id === null || draft === null) return;
		if (!confirmDelete) {
			confirmDelete = true;

			return;
		}
		busy = true;
		try {
			await app.api.prepLists.delete(draft.id);
			toast.success(`${draft.name} deleted`);
			await load();
			draft = null;
		} catch (error) {
			toast.error(describeApiError(error, 'Could not delete the prep list.'));
		} finally {
			busy = false;
		}
	}

	const projectNames = (ids: readonly string[]): string[] =>
		ids.flatMap((id) => projects.find((project) => project.id === id)?.name ?? []);
</script>

<Sheet.Root bind:open>
	<Sheet.Content
		side="right"
		class="flex w-[min(520px,100vw)] flex-col gap-0 border-line bg-panel p-0 data-[side=right]:w-[min(520px,100vw)] data-[side=right]:sm:max-w-[520px]"
	>
		<Sheet.Header class="border-b border-line2 px-5 py-4">
			<div class="flex items-center gap-2">
				{#if draft !== null}
					<Button
						variant="ghost"
						size="icon-sm"
						class="-ml-1.5 text-ink3"
						aria-label="Back to all prep lists"
						onclick={() => (draft = null)}
					>
						<ArrowLeftIcon />
					</Button>
				{/if}
				<div class="min-w-0">
					<Sheet.Title class="truncate text-[16px]">
						{draft === null
							? 'Prep lists'
							: draft.id === null
								? 'New prep list'
								: draft.name || 'Untitled list'}
					</Sheet.Title>
					<Sheet.Description class="text-[12.5px]">
						{draft === null
							? 'Reusable checklists a new sprint starts its prep with. Give a project a default list.'
							: 'The steps every sprint starts with. Each sprint can still change its own copy.'}
					</Sheet.Description>
				</div>
			</div>
		</Sheet.Header>

		{#if draft === null}
			<div class="grid min-h-0 flex-1 content-start gap-1.5 overflow-y-auto px-3 py-3">
				{#if loading && lists.length === 0}
					{#each [0, 1, 2] as index (index)}
						<Skeleton class="h-14 rounded-lg bg-hover" />
					{/each}
				{:else}
					{#each lists as list (list.id)}
						{@const names = projectNames(list.project_ids)}
						<Button
							variant="ghost"
							class="h-auto w-full justify-start gap-3 rounded-lg px-3 py-2.5 text-left font-normal hover:bg-hover"
							onclick={() => edit(list)}
						>
							<span
								class="flex size-8 shrink-0 items-center justify-center rounded-md bg-lava/12 text-lava2"
							>
								<ListChecksIcon class="size-4" />
							</span>
							<span class="grid min-w-0 flex-1 gap-0.5">
								<span class="truncate text-[13.5px] font-medium text-ink">{list.name}</span>
								<span class="truncate text-[12px] text-ink3">
									{list.steps.length}
									{list.steps.length === 1 ? 'step' : 'steps'}
									{#if names.length > 0}· default for {names.join(', ')}{/if}
								</span>
							</span>
						</Button>
					{:else}
						<p class="px-3 py-8 text-center text-[12.5px] text-ink3">
							No prep lists yet. New sprints start with the standard steps.
						</p>
					{/each}
				{/if}
			</div>
			<div class="border-t border-line2 px-5 py-3">
				<Button size="sm" onclick={() => edit(null)}><PlusIcon /> New prep list</Button>
			</div>
		{:else}
			<form
				class="flex min-h-0 flex-1 flex-col"
				onsubmit={(event) => {
					event.preventDefault();
					void save();
				}}
			>
				<div class="grid min-h-0 flex-1 content-start gap-5 overflow-y-auto px-5 py-4">
					<div class="grid gap-1">
						<input
							bind:value={draft.name}
							placeholder="List name, e.g. Client sprint"
							aria-label="List name"
							aria-invalid={nameError !== null}
							maxlength={60}
							class={cn(bare, 'h-9 text-[18px] font-semibold')}
						/>
						{#if nameError !== null}<p class="text-[12px] text-bad">{nameError}</p>{/if}
					</div>

					<section class="grid gap-1.5">
						<div class="flex items-center gap-2">
							<h3 class={label}>Steps</h3>
							<span class="text-[11px] text-ink3 tnum">{draft.steps.length}/{MAX_STEPS}</span>
						</div>
						<ul class="grid rounded-lg border border-line2">
							{#each draft.steps, index (index)}
								<li
									class="group/step flex h-9 items-center gap-2 border-b border-line2 px-2 last:border-b-0 focus-within:bg-hover"
								>
									<span class="w-5 shrink-0 text-right text-[11.5px] text-ink3 tnum">
										{index + 1}
									</span>
									<input
										bind:value={draft.steps[index]}
										aria-label={`Step ${String(index + 1)}`}
										maxlength={200}
										class={cn(bare, 'text-[13px]')}
									/>
									<Button
										variant="ghost"
										size="icon-xs"
										class="text-ink3 opacity-0 group-hover/step:opacity-100 focus-visible:opacity-100"
										aria-label={`Remove step ${String(index + 1)}`}
										onclick={() => {
											if (draft !== null)
												draft.steps = draft.steps.filter((_step, at) => at !== index);
										}}
									>
										<XIcon />
									</Button>
								</li>
							{/each}
							<li class="flex h-9 items-center gap-2 px-2 focus-within:bg-hover">
								<PlusIcon class="size-3.5 shrink-0 text-ink3" />
								<input
									bind:value={newStep}
									placeholder={draft.steps.length >= MAX_STEPS ? 'This list is full' : 'Add a step'}
									disabled={draft.steps.length >= MAX_STEPS}
									aria-label="New step"
									maxlength={200}
									class={cn(bare, 'text-[13px]')}
									onkeydown={(event: KeyboardEvent) => {
										if (event.key !== 'Enter') return;
										event.preventDefault();
										addStep();
									}}
								/>
							</li>
						</ul>
					</section>

					<section class="grid gap-2">
						<h3 class={label}>Default for projects</h3>
						<div class="flex flex-wrap items-center gap-1.5">
							{#each projectNames(draft.projectIds) as name, index (draft.projectIds[index])}
								<span
									class="inline-flex h-7 items-center gap-1.5 rounded-md border border-line pr-1 pl-2 text-[12.5px] text-ink"
								>
									<FolderIcon class="size-3.5 text-ink3" />{name}
									<Button
										variant="ghost"
										size="icon-xs"
										class="size-5 rounded text-ink3 hover:text-ink"
										aria-label={`Remove ${name}`}
										onclick={() => toggleProject(draft?.projectIds[index] ?? '')}
									>
										<XIcon class="size-3" />
									</Button>
								</span>
							{/each}
							<DropdownMenu.Root>
								<DropdownMenu.Trigger class={CHIP} aria-label="Add a project">
									<PlusIcon class="size-3.5" /> Project
								</DropdownMenu.Trigger>
								<DropdownMenu.Content align="start" class="max-h-80 w-72 overflow-y-auto">
									{#each projects as project (project.id)}
										{@const other = usedBy(project.id)}
										<DropdownMenu.CheckboxItem
											checked={draft.projectIds.includes(project.id)}
											closeOnSelect={false}
											onCheckedChange={() => toggleProject(project.id)}
										>
											<span class="min-w-0 flex-1 truncate">{project.name}</span>
											<span class="truncate text-[11.5px] text-ink3">
												{other === undefined ? project.spaceName : `uses ${other.name}`}
											</span>
										</DropdownMenu.CheckboxItem>
									{:else}
										<p class="px-2 py-1.5 text-[12.5px] text-ink3">No projects yet.</p>
									{/each}
								</DropdownMenu.Content>
							</DropdownMenu.Root>
						</div>
						<p class="text-[12px] text-ink3">
							New sprints for these projects start with this list. A project has one default.
						</p>
					</section>
				</div>

				<div class="flex items-center gap-2 border-t border-line2 bg-panel/60 px-5 py-3">
					{#if draft.id !== null}
						<Button
							variant="ghost"
							size="sm"
							class={cn('text-ink3 hover:text-bad', confirmDelete && 'text-bad')}
							disabled={busy}
							onclick={() => void remove()}
						>
							<Trash2Icon />
							{confirmDelete ? 'Click again to delete' : 'Delete'}
						</Button>
					{/if}
					<Button variant="ghost" size="sm" class="ml-auto" onclick={() => (draft = null)}>
						Cancel
					</Button>
					<Button type="submit" size="sm" disabled={busy}>
						{#if busy}<Spinner />{/if}
						{draft.id === null ? 'Create list' : 'Save'}
					</Button>
				</div>
			</form>
		{/if}
	</Sheet.Content>
</Sheet.Root>
