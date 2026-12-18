<script lang="ts">
	import CalendarRangeIcon from '@lucide/svelte/icons/calendar-range';
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import EuroIcon from '@lucide/svelte/icons/euro';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import HourglassIcon from '@lucide/svelte/icons/hourglass';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import RocketIcon from '@lucide/svelte/icons/rocket';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { PrepListResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { addDays, daysBetween } from '#lib/features/sprints/calendar/month-grid.js';
	import { formatRange, todayIso } from '#lib/features/sprints/sprint-list.js';
	import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
	import { CHIP } from '#lib/features/tasks/create/chip-classes.js';
	import DateChip from '#lib/features/tasks/create/DateChip.svelte';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { projectOptions, sprintDatesFor } from '../plan-sprint';
	import { monthLabel, monthOf, parseDuration } from '../planning';
	import type { PlanningState } from '../planning-state.svelte';
	import { FALLBACK_PREP, prepListFor } from '../prep-lists';
	import InputChip from './InputChip.svelte';

	/**
	 * "New sprint" from the planning (ClickUp's create modal): the prep stage. A planning task with
	 * the details (month, description, estimate, sale price) and a "Prep" checklist that starts from
	 * a prep list (the project's default, when a project is picked); "Plan" later makes it a sprint
	 * in a project.
	 */
	type Props = {
		open: boolean;
		planning: PlanningState;
		spaces: readonly SpaceNode[];
		months: readonly string[];
		month: string;
		/** Opens the prep list manager; absent for people who cannot manage sprints. */
		onManageLists?: () => void;
	};
	let { open = $bindable(false), planning, spaces, months, month, onManageLists }: Props = $props();

	const app = getAppProvider();
	const bare =
		'w-full bg-transparent text-ink outline-none placeholder:text-ink3 aria-invalid:placeholder:text-bad';

	const projects = $derived(projectOptions(spaces));

	let name = $state('');
	let description = $state('');
	let chosenMonth = $state('');
	let startDate = $state<string | null>(null);
	let endDate = $state<string | null>(null);
	let estimate = $state('');
	let prices = $state<Record<string, string>>({});
	let projectId = $state<string | null>(null);
	let lists = $state<PrepListResponse[]>([]);
	let listsLoading = $state(false);
	let listId = $state('');
	let steps = $state<string[]>([]);
	let newStep = $state('');
	let errors = $state<{ name?: string; estimate?: string; dates?: string }>({});
	let busy = $state(false);
	let nameInput = $state<HTMLInputElement | null>(null);

	const project = $derived(projects.find((option) => option.id === projectId) ?? null);
	const list = $derived(lists.find((option) => option.id === listId) ?? null);
	const listName = $derived(list?.name ?? (lists.length === 0 ? FALLBACK_PREP.name : 'No list'));

	$effect(() => {
		if (!open) return;
		name = '';
		description = '';
		const dates = sprintDatesFor(month, todayIso());

		chosenMonth = month;
		startDate = dates.startDate;
		endDate = dates.endDate;
		estimate = '';
		prices = {};
		projectId = null;
		listId = '';
		steps = [...FALLBACK_PREP.steps];
		newStep = '';
		errors = {};
		void loadLists();
	});

	async function loadLists(): Promise<void> {
		listsLoading = true;
		try {
			lists = await app.api.prepLists.list();
			usePrepList(prepListFor(lists, projectId));
		} catch {
			lists = []; // the standard steps stay; the dialog still works
		} finally {
			listsLoading = false;
		}
	}

	function usePrepList(next: PrepListResponse | null): void {
		listId = next?.id ?? '';
		steps = [...(next?.steps ?? FALLBACK_PREP.steps)];
	}

	function pickProject(id: string | null): void {
		projectId = id;
		usePrepList(prepListFor(lists, id));
	}

	/** The work shows in the planning under the month it starts in. */
	function pickStart(value: string | null): void {
		startDate = value;
		if (value !== null) chosenMonth = monthOf(value);
		if (value !== null && endDate !== null && endDate < value) endDate = null;
	}

	/** A month the range does not start in moves the range there (two weeks from its Monday). */
	function pickMonth(next: string): void {
		chosenMonth = next;
		if (startDate !== null && monthOf(startDate) === next) return;
		const dates = sprintDatesFor(next, todayIso());
		const length =
			startDate !== null && endDate !== null
				? Math.max(daysBetween(startDate, endDate).length - 1, 0)
				: 13;

		startDate = dates.startDate;
		endDate = addDays(dates.startDate, length);
	}

	/** Months the range covers past its first, for the note under the chips. */
	const spansMonths = $derived(
		startDate !== null && endDate !== null && monthOf(startDate) !== monthOf(endDate)
	);

	function addStep(): void {
		const text = newStep.trim();

		if (text === '') return;
		steps = [...steps, text];
		newStep = '';
	}

	function money(raw: string): number | null {
		const text = raw.trim().replace(/[€\s]/g, '').replace(/\./g, '').replace(',', '.');
		const value = Number(text);

		return text === '' || Number.isNaN(value) ? null : value;
	}

	async function create(): Promise<void> {
		const title = name.trim();
		const minutes = estimate.trim() === '' ? null : parseDuration(estimate);

		errors = {};
		if (title === '') errors.name = 'Give the sprint a name.';
		if (minutes === null && estimate.trim() !== '')
			errors.estimate = 'Use hours like 40h or 32h 30m.';
		if (startDate !== null && endDate !== null && endDate < startDate)
			errors.dates = 'The end date is before the start date.';
		if (Object.keys(errors).length > 0) {
			if (errors.name !== undefined) nameInput?.focus();

			return;
		}

		busy = true;
		try {
			const task = await app.api.tasks.createGroupsTasks(planning.groupId, {
				title,
				description: description.trim() === '' ? null : description.trim(),
				start_date: startDate,
				due_date: endDate
			});

			await app.api.time.setPlannedMonth(task.id, { planned_month: chosenMonth });
			if (minutes !== null) await app.api.time.setEstimate(task.id, { minutes });
			for (const field of planning.numberFields) {
				const value = money(prices[field.id] ?? '');

				if (value !== null) await app.api.fields.set(task.id, field.id, { value });
			}
			if (steps.length > 0) {
				const checklist = await app.api.checklists.createTasksChecklists(task.id, { name: 'Prep' });

				for (const text of steps)
					await app.api.checklists.createChecklistsItems(checklist.id, { text, assignee_id: null });
			}
			toast.success(`${title} added to ${monthLabel(chosenMonth)}`);
			open = false;
			await refreshAll();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not add the sprint.'));
		} finally {
			busy = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content
		class="max-h-[90vh] gap-0 overflow-hidden border-line p-0 sm:max-w-[680px]"
		onOpenAutoFocus={(event: Event) => {
			event.preventDefault();
			nameInput?.focus();
		}}
		onkeydown={(event: KeyboardEvent) => {
			if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
				event.preventDefault();
				void create();
			}
		}}
	>
		<Dialog.Title class="sr-only">New sprint</Dialog.Title>
		<Dialog.Description class="sr-only">
			Prep a sprint: its month, estimate, price and prep checklist. Cmd+Enter adds it.
		</Dialog.Description>

		<form
			class="flex min-h-0 flex-col"
			onsubmit={(event) => {
				event.preventDefault();
				void create();
			}}
		>
			<div class="flex items-center gap-2 border-b border-line2 px-5 py-2.5 pr-12">
				<span
					class="inline-flex h-6 items-center gap-1.5 rounded-md bg-lava/12 px-2 text-[12px] font-medium text-lava2"
				>
					<RocketIcon class="size-3.5" /> Sprint
				</span>
				<span class="text-[12.5px] text-ink3">
					in prep · plan it into a project when it is ready
				</span>
			</div>

			<div class="min-h-0 overflow-y-auto">
				<div class="grid gap-1 px-5 pt-4">
					<input
						bind:this={nameInput}
						bind:value={name}
						placeholder="Sprint name"
						aria-label="Sprint name"
						aria-invalid={errors.name !== undefined}
						maxlength={200}
						class={cn(bare, 'h-10 text-[22px] font-semibold')}
					/>
					{#if errors.name !== undefined}<p class="text-[12px] text-bad">{errors.name}</p>{/if}
					<textarea
						bind:value={description}
						rows={3}
						placeholder="What should this sprint deliver? This becomes the sprint goal."
						aria-label="Description"
						class={cn(bare, 'min-h-20 resize-none py-2 text-[13.5px] leading-relaxed')}></textarea>
				</div>

				<div class="flex flex-wrap items-center gap-1.5 border-t border-line2 px-5 py-3">
					<DropdownMenu.Root>
						<DropdownMenu.Trigger class={cn(CHIP, 'text-ink')} aria-label="Month">
							<CalendarRangeIcon class="size-3.5 text-ink3" />
							{chosenMonth === '' ? 'Month' : monthLabel(chosenMonth)}
						</DropdownMenu.Trigger>
						<DropdownMenu.Content align="start" class="max-h-72 w-48 overflow-y-auto">
							{#each months as option (option)}
								<DropdownMenu.Item onSelect={() => pickMonth(option)}>
									{monthLabel(option)}
									{#if option === chosenMonth}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
								</DropdownMenu.Item>
							{/each}
						</DropdownMenu.Content>
					</DropdownMenu.Root>

					<DateChip label="Start date" value={startDate} onChange={pickStart} />
					<span class="text-ink3" aria-hidden="true">→</span>
					<DateChip
						label="End date"
						value={endDate}
						invalid={errors.dates !== undefined}
						onChange={(value: string | null) => (endDate = value)}
					/>

					<DropdownMenu.Root>
						<DropdownMenu.Trigger
							class={cn(CHIP, project !== null && 'text-ink')}
							aria-label="Project"
						>
							<FolderIcon class="size-3.5" />
							{project?.name ?? 'Project'}
						</DropdownMenu.Trigger>
						<DropdownMenu.Content align="start" class="max-h-80 w-64 overflow-y-auto">
							<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
								For project
							</DropdownMenu.Label>
							{#each projects as option (option.id)}
								<DropdownMenu.Item onSelect={() => pickProject(option.id)}>
									<FolderIcon class="size-3.5 text-ink3" />
									<span class="min-w-0 flex-1 truncate">{option.name}</span>
									{#if option.id === projectId}
										<CheckIcon class="size-3.5 text-lava2" />
									{:else}
										<span class="truncate text-[11.5px] text-ink3">{option.spaceName}</span>
									{/if}
								</DropdownMenu.Item>
							{:else}
								<p class="px-2 py-1.5 text-[12.5px] text-ink3">No projects yet.</p>
							{/each}
							{#if projectId !== null}
								<DropdownMenu.Separator />
								<DropdownMenu.Item onSelect={() => pickProject(null)}>
									No project yet
								</DropdownMenu.Item>
							{/if}
						</DropdownMenu.Content>
					</DropdownMenu.Root>

					<InputChip
						label="Time estimate"
						icon={HourglassIcon}
						bind:value={estimate}
						placeholder="60h"
						hint="Hours and minutes, like 40h or 32h 30m."
						invalid={errors.estimate !== undefined}
					/>
					{#each planning.numberFields as number (number.id)}
						<InputChip
							label={number.name}
							icon={EuroIcon}
							bind:value={
								() => prices[number.id] ?? '', (value: string) => (prices[number.id] = value)
							}
							placeholder="10.000"
							inputmode="decimal"
							format={(text: string) => `€ ${text}`}
						/>
					{/each}
				</div>
				{#if errors.estimate !== undefined || errors.dates !== undefined}
					<p class="-mt-1 px-5 pb-2 text-[12px] text-bad">{errors.dates ?? errors.estimate}</p>
				{:else if spansMonths && startDate !== null && endDate !== null}
					<p class="-mt-1 px-5 pb-2 text-[12px] text-ink3">
						Runs {formatRange(startDate, endDate)}; the planning shows it under {monthLabel(
							chosenMonth
						)}.
					</p>
				{/if}

				<section class="border-t border-line2 px-5 py-4" aria-labelledby="prep-steps-title">
					<div class="mb-2 flex items-center gap-2">
						<h3
							id="prep-steps-title"
							class="flex items-center gap-1.5 text-[13px] font-semibold text-ink"
						>
							<ListChecksIcon class="size-4 text-ink3" /> Prep checklist
						</h3>
						<span class="text-[12px] text-ink3 tnum">{steps.length}</span>
						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, 'ml-auto h-6 text-ink')}
								disabled={listsLoading}
								aria-label={`Prep list: ${listName}`}
							>
								{#if listsLoading}<Spinner class="size-3" />{/if}
								{listName}
								<ChevronDownIcon class="size-3.5 text-ink3" />
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="end" class="max-h-80 w-64 overflow-y-auto">
								<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
									Start from
								</DropdownMenu.Label>
								{#each lists as option (option.id)}
									<DropdownMenu.Item onSelect={() => usePrepList(option)}>
										<ListChecksIcon class="size-3.5 text-ink3" />
										<span class="min-w-0 flex-1 truncate">{option.name}</span>
										{#if projectId !== null && option.project_ids.includes(projectId)}
											<span class="text-[11px] text-ink3">default</span>
										{/if}
										{#if option.id === listId}<CheckIcon class="size-3.5 text-lava2" />{/if}
									</DropdownMenu.Item>
								{/each}
								{#if lists.length > 0}<DropdownMenu.Separator />{/if}
								<DropdownMenu.Item onSelect={() => ((listId = ''), (steps = []))}>
									Empty checklist
								</DropdownMenu.Item>
								{#if onManageLists !== undefined}
									<DropdownMenu.Item onSelect={onManageLists}>
										<Settings2Icon class="size-3.5 text-ink3" /> Manage prep lists…
									</DropdownMenu.Item>
								{/if}
							</DropdownMenu.Content>
						</DropdownMenu.Root>
					</div>
					<ul class="grid">
						{#each steps as step, index (`${String(index)}-${step}`)}
							<li
								class="group/step flex h-8 items-center gap-2.5 rounded-md px-2 text-[13px] text-ink hover:bg-hover"
							>
								<span class="size-3.5 shrink-0 rounded-[4px] border border-line" aria-hidden="true"
								></span>
								<span class="min-w-0 flex-1 truncate">{step}</span>
								<Button
									variant="ghost"
									size="icon-xs"
									class="text-ink3 opacity-0 group-hover/step:opacity-100 focus-visible:opacity-100"
									aria-label={`Remove ${step}`}
									onclick={() => (steps = steps.filter((_, at) => at !== index))}
								>
									<XIcon />
								</Button>
							</li>
						{/each}
						<li class="flex h-8 items-center gap-2.5 rounded-md px-2 focus-within:bg-hover">
							<PlusIcon class="size-3.5 shrink-0 text-ink3" />
							<input
								bind:value={newStep}
								placeholder="Add a step"
								aria-label="New checklist step"
								class={cn(bare, 'text-[13px]')}
								onkeydown={(event: KeyboardEvent) => {
									if (event.key !== 'Enter' || event.metaKey || event.ctrlKey) return;
									event.preventDefault();
									addStep();
								}}
								onblur={addStep}
							/>
						</li>
					</ul>
				</section>
			</div>

			<div class="flex items-center gap-2 border-t border-line2 bg-panel/60 px-5 py-3">
				<span class="text-[12px] text-ink3">
					Goes to {chosenMonth === '' ? 'the planning' : monthLabel(chosenMonth)} as prep work{#if startDate !== null && endDate !== null},
						{formatRange(startDate, endDate)}{/if}.
				</span>
				<Button variant="ghost" size="sm" class="ml-auto" onclick={() => (open = false)}>
					Cancel
				</Button>
				<Button type="submit" size="sm" disabled={busy}>
					{#if busy}<Spinner /> Creating…{:else}Create sprint{/if}
					<kbd class="ml-1 rounded bg-white/15 px-1 font-sans text-[10.5px]">⌘↵</kbd>
				</Button>
			</div>
		</form>
	</Dialog.Content>
</Dialog.Root>
