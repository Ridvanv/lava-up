<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import FlagIcon from '@lucide/svelte/icons/flag';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import IterationCwIcon from '@lucide/svelte/icons/iteration-cw';
	import ListIcon from '@lucide/svelte/icons/list';
	import MountainIcon from '@lucide/svelte/icons/mountain';
	import TagIcon from '@lucide/svelte/icons/tag';
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import { toast } from 'svelte-sonner';
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { TaskPriority, TaskResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { PriorityIcon, PRIORITY_LABELS } from '#lib/components/custom/priority-icon/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { AvatarStack, UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import SprintPointOptions from '../components/SprintPointOptions.svelte';
	import { sprintPointSelection } from '../sprint-points';
	import { CHIP } from './chip-classes';
	import {
		EPIC_COLORS,
		emptyEpicDraft,
		emptyTaskDraft,
		epicRequest,
		taskRequest,
		toggleIn,
		validateEpic,
		validateTask,
		type CreateKind,
		type DraftErrors,
		type EpicDraft,
		type TaskDraft
	} from './create-draft';
	import { CreateOptions } from './create-options.svelte';
	import DateChip from './DateChip.svelte';

	// ClickUp's "Create" modal: a Task tab with every detail a task can start with (the quick way stays
	// the inline "+ Task" row), and an Epic tab, which always asks for the details: what it is for, its
	// colour and its dates. Opens from the "+ Task" button's menu in the backlog and the sprint views.
	type Props = {
		open: boolean;
		kind: CreateKind;
		workspaceId: string;
		lists: readonly { id: string; name: string }[];
		/** The list a new item starts in. */
		listId: string;
		/** In a sprint view: new tasks are planned into it, and the list is the sprint's. */
		sprintId?: string | null;
		onCreated?: (kind: CreateKind) => void;
	};
	let {
		open = $bindable(false),
		kind = $bindable('task'),
		workspaceId,
		lists,
		listId,
		sprintId = null,
		onCreated
	}: Props = $props();

	const app = getAppProvider();
	const shell = getShellState();
	const options = new CreateOptions(app);
	const PRIORITIES: readonly TaskPriority[] = ['urgent', 'high', 'normal', 'low'];
	const lockedList = $derived(sprintId !== null);

	let task = $state<TaskDraft>(emptyTaskDraft(''));
	let epic = $state<EpicDraft>(emptyEpicDraft(''));
	let errors = $state<DraftErrors>({});
	let busy = $state(false);
	let nameInput = $state<HTMLInputElement | null>(null);

	const currentList = $derived(kind === 'task' ? task.listId : epic.listId);
	const listName = $derived(lists.find((item) => item.id === currentList)?.name ?? 'Pick a list');
	const status = $derived(
		options.statuses.find((item) => item.id === task.statusId) ??
			options.statuses.find((item) => item.is_default) ??
			options.statuses[0] ??
			null
	);
	const sprints = $derived(
		shell.sprintsOf(task.listId).filter((sprint) => sprint.status !== 'completed')
	);
	const sprintName = $derived(sprints.find((sprint) => sprint.id === task.sprintId)?.name ?? null);
	const epicPicked = $derived(options.epics.find((item) => item.id === task.epicId) ?? null);

	// Every opening starts from blank drafts in the caller's list (and sprint).
	$effect(() => {
		if (!open) return;
		untrack(() => {
			task = emptyTaskDraft(listId, sprintId);
			epic = emptyEpicDraft(listId);
			errors = {};
		});
	});

	// The name field takes focus on opening and on switching between Task and Epic.
	$effect(() => {
		if (open && nameInput !== null) nameInput.focus();
	});

	// The chosen list's statuses, people and epics (and the space's tags).
	const loadList = $derived(open ? currentList : '');
	$effect(() => {
		if (loadList !== '') void options.load(loadList, workspaceId);
	});

	function pickList(id: string): void {
		if (kind === 'task')
			task = { ...emptyTaskDraft(id), title: task.title, description: task.description };
		else epic = { ...epic, listId: id };
	}

	async function createTask(): Promise<void> {
		errors = validateTask(task);
		if (Object.keys(errors).length > 0) return;
		const draft = task;

		busy = true;
		try {
			const created = await app.api.tasks.createGroupsTasks(draft.listId, taskRequest(draft));
			const followUps = await Promise.allSettled([
				draft.sprintId === null
					? null
					: app.api.sprints.addTasks(draft.sprintId, { task_ids: [created.id] }),
				draft.epicId === null ? null : app.api.tasks.setEpic(created.id, { epic_id: draft.epicId }),
				...draft.assignees.map((person) => app.api.tasks.addAssignee(created.id, person.user_id)),
				...draft.tags.map((tag) => app.api.tasks.addTag(created.id, tag.id))
			]);

			open = false;
			announce(
				created,
				followUps.some((result) => result.status === 'rejected')
			);
			onCreated?.('task');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not create the task.'));
		} finally {
			busy = false;
		}
	}

	function announce(created: TaskResponse, partly: boolean): void {
		const open = {
			label: 'Open',
			onClick: () => void goto(resolve('/(protected)/tasks/[taskId]', { taskId: created.id }))
		};

		if (partly)
			toast.warning(`${created.key} created, but some details could not be saved.`, {
				action: open
			});
		else toast.success(`${created.key} created`, { action: open });
	}

	async function createEpic(): Promise<void> {
		errors = validateEpic(epic);
		if (Object.keys(errors).length > 0) return;

		busy = true;
		try {
			const created = await app.api.epics.create(epic.listId, epicRequest(epic));

			open = false;
			toast.success(`Epic “${created.name}” created`);
			onCreated?.('epic');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not create the epic.'));
		} finally {
			busy = false;
		}
	}

	function submit(): void {
		if (busy) return;
		void (kind === 'task' ? createTask() : createEpic());
	}

	const tabClass =
		'h-10 rounded-none px-1 text-[13.5px] font-normal text-ink2 hover:bg-transparent hover:text-ink aria-selected:font-medium aria-selected:text-ink aria-selected:shadow-[inset_0_-2px_0_var(--color-lava2)]';
	const bare =
		'w-full bg-transparent text-ink outline-none placeholder:text-ink3 aria-invalid:placeholder:text-bad';
</script>

<Dialog.Root bind:open>
	<Dialog.Content
		class="gap-0 overflow-hidden border-line p-0 sm:max-w-[720px]"
		onOpenAutoFocus={(event: Event) => {
			event.preventDefault();
			nameInput?.focus();
		}}
		onkeydown={(event: KeyboardEvent) => {
			if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
				event.preventDefault();
				submit();
			}
		}}
	>
		<Dialog.Title class="sr-only">
			{kind === 'task' ? 'Create a task' : 'Create an epic'}
		</Dialog.Title>
		<Dialog.Description class="sr-only">
			{kind === 'task'
				? 'A task with its details. Cmd+Enter creates it.'
				: 'An epic groups tasks toward one goal. Cmd+Enter creates it.'}
		</Dialog.Description>
		<div class="flex items-center gap-4 border-b border-line2 px-5 pr-12" role="tablist">
			<Button
				variant="ghost"
				role="tab"
				aria-selected={kind === 'task'}
				class={tabClass}
				onclick={() => (kind = 'task')}
			>
				Task
			</Button>
			<Button
				variant="ghost"
				role="tab"
				aria-selected={kind === 'epic'}
				class={tabClass}
				onclick={() => (kind = 'epic')}
			>
				Epic
			</Button>
		</div>

		<form
			class="grid gap-0"
			onsubmit={(event) => {
				event.preventDefault();
				submit();
			}}
		>
			<div class="flex items-center gap-2 px-5 pt-4">
				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						class={cn(CHIP, 'text-ink')}
						disabled={lockedList && kind === 'task'}
						aria-label={`List: ${listName}`}
					>
						<ListIcon class="size-3.5 text-ink3" />
						{listName}
						{#if !(lockedList && kind === 'task')}<ChevronDownIcon
								class="size-3.5 text-ink3"
							/>{/if}
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="start" class="w-56">
						<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
							Create in
						</DropdownMenu.Label>
						{#each lists as item (item.id)}
							<DropdownMenu.Item onSelect={() => pickList(item.id)}>
								<ListIcon class="size-3.5 text-ink3" />{item.name}
								{#if item.id === currentList}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
							</DropdownMenu.Item>
						{/each}
					</DropdownMenu.Content>
				</DropdownMenu.Root>
				{#if kind === 'task' && sprintName !== null && lockedList}
					<span class="flex h-7 items-center gap-1.5 text-[12.5px] text-ink3">
						<IterationCwIcon class="size-3.5" /> Planned into {sprintName}
					</span>
				{/if}
			</div>

			{#if kind === 'task'}
				<div class="grid gap-1 px-5 pt-3">
					<input
						bind:this={nameInput}
						bind:value={task.title}
						placeholder="Task name"
						aria-label="Task name"
						aria-invalid={errors.title !== undefined}
						maxlength={200}
						class={cn(bare, 'h-10 text-[22px] font-semibold')}
					/>
					{#if errors.title !== undefined}<p class="text-[12px] text-bad">{errors.title}</p>{/if}
					<textarea
						bind:value={task.description}
						rows={5}
						placeholder="Add a description… Markdown works (# heading, - list, **bold**)"
						aria-label="Description"
						class={cn(bare, 'min-h-28 resize-none py-2 text-[13.5px] leading-relaxed')}></textarea>
				</div>

				<div class="flex flex-wrap items-center gap-1.5 border-t border-line2 px-5 py-3">
					{#if options.loading && options.statuses.length === 0}
						{#each [72, 96, 84, 80, 70, 64] as width, index (index)}
							<Skeleton class="h-7 rounded-md bg-hover" style={`width: ${String(width)}px`} />
						{/each}
					{:else}
						<DropdownMenu.Root>
							<DropdownMenu.Trigger class={cn(CHIP, 'text-ink')} aria-label="Status">
								{#if status !== null}
									<StatusIcon category={status.category} color={status.color} class="size-3.5" />
									<span class="uppercase">{status.name}</span>
								{:else}Status{/if}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="w-52">
								{#each options.statuses as item (item.id)}
									<DropdownMenu.Item onSelect={() => (task.statusId = item.id)}>
										<StatusIcon category={item.category} color={item.color} class="size-3.5" />
										{item.name}
										{#if item.id === status?.id}<CheckIcon
												class="ml-auto size-3.5 text-lava2"
											/>{/if}
									</DropdownMenu.Item>
								{/each}
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, task.assignees.length > 0 && 'text-ink')}
								aria-label="Assignees"
							>
								{#if task.assignees.length === 0}
									<UserPlusIcon class="size-3.5" /> Assignee
								{:else}
									<AvatarStack people={task.assignees} size="xs" />
									{task.assignees.length === 1
										? task.assignees[0]?.display_name
										: `${String(task.assignees.length)} people`}
								{/if}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="max-h-72 w-60 overflow-y-auto">
								{#each options.members as member (member.user_id)}
									{@const on = task.assignees.some((person) => person.user_id === member.user_id)}
									<DropdownMenu.CheckboxItem
										checked={on}
										closeOnSelect={false}
										onCheckedChange={() =>
											(task.assignees = toggleIn(
												task.assignees,
												{ user_id: member.user_id, display_name: member.display_name },
												(person) => person.user_id
											))}
									>
										<UserAvatar userId={member.user_id} name={member.display_name} size="xs" />
										{member.display_name}
									</DropdownMenu.CheckboxItem>
								{:else}
									<p class="px-2 py-1.5 text-[12.5px] text-ink3">No active members in this list.</p>
								{/each}
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						<DateChip
							label="Start date"
							value={task.startDate}
							onChange={(value: string | null) => (task.startDate = value)}
						/>
						<DateChip
							label="Due date"
							value={task.dueDate}
							invalid={errors.dates !== undefined}
							onChange={(value: string | null) => (task.dueDate = value)}
						/>

						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, task.priority !== null && 'text-ink')}
								aria-label="Priority"
							>
								{#if task.priority === null}
									<FlagIcon class="size-3.5" /> Priority
								{:else}
									<PriorityIcon priority={task.priority} showLabel={false} />
									{PRIORITY_LABELS[task.priority]}
								{/if}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="w-44">
								{#each PRIORITIES as option (option)}
									<DropdownMenu.Item onSelect={() => (task.priority = option)}>
										<PriorityIcon priority={option} showLabel={false} />{PRIORITY_LABELS[option]}
										{#if task.priority === option}<CheckIcon
												class="ml-auto size-3.5 text-lava2"
											/>{/if}
									</DropdownMenu.Item>
								{/each}
								<DropdownMenu.Separator />
								<DropdownMenu.Item onSelect={() => (task.priority = null)}>Clear</DropdownMenu.Item>
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, task.tags.length > 0 && 'text-ink')}
								aria-label="Tags"
							>
								<TagIcon class="size-3.5" />
								{task.tags.length === 0
									? 'Tags'
									: task.tags.length === 1
										? task.tags[0]?.name
										: `${String(task.tags.length)} tags`}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="max-h-72 w-56 overflow-y-auto">
								{#each options.tags as tag (tag.id)}
									<DropdownMenu.CheckboxItem
										checked={task.tags.some((item) => item.id === tag.id)}
										closeOnSelect={false}
										onCheckedChange={() =>
											(task.tags = toggleIn(
												task.tags,
												{ id: tag.id, name: tag.name, color: tag.color },
												(item) => item.id
											))}
									>
										<span class="size-2.5 rounded-full" style={`background: ${tag.color}`}></span>
										{tag.name}
									</DropdownMenu.CheckboxItem>
								{:else}
									<p class="px-2 py-1.5 text-[12.5px] text-ink3">This space has no tags yet.</p>
								{/each}
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, task.points !== null && 'text-ink')}
								aria-label="Sprint points"
							>
								<HexagonIcon class="size-3.5" />
								{task.points === null ? 'Points' : `${String(task.points)} pts`}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="w-40">
								<SprintPointOptions
									selected={sprintPointSelection(task.points)}
									onSelect={(points: number | null) => (task.points = points)}
								/>
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						<DropdownMenu.Root>
							<DropdownMenu.Trigger
								class={cn(CHIP, epicPicked !== null && 'text-ink')}
								aria-label="Epic"
							>
								{#if epicPicked === null}
									<MountainIcon class="size-3.5" /> Epic
								{:else}
									<span class="size-2.5 rounded-sm" style={`background: ${epicPicked.color}`}
									></span>
									<span class="max-w-40 truncate">{epicPicked.name}</span>
								{/if}
							</DropdownMenu.Trigger>
							<DropdownMenu.Content align="start" class="max-h-72 w-60 overflow-y-auto">
								{#each options.epics as item (item.id)}
									<DropdownMenu.Item onSelect={() => (task.epicId = item.id)}>
										<span class="size-2.5 rounded-sm" style={`background: ${item.color}`}></span>
										<span class="truncate">{item.name}</span>
										{#if item.id === task.epicId}<CheckIcon
												class="ml-auto size-3.5 text-lava2"
											/>{/if}
									</DropdownMenu.Item>
								{:else}
									<p class="px-2 py-1.5 text-[12.5px] text-ink3">No epics in this list yet.</p>
								{/each}
								<DropdownMenu.Separator />
								<DropdownMenu.Item onSelect={() => (kind = 'epic')}>
									Create an epic…
								</DropdownMenu.Item>
								{#if task.epicId !== null}
									<DropdownMenu.Item onSelect={() => (task.epicId = null)}>
										No epic
									</DropdownMenu.Item>
								{/if}
							</DropdownMenu.Content>
						</DropdownMenu.Root>

						{#if !lockedList}
							<DropdownMenu.Root>
								<DropdownMenu.Trigger
									class={cn(CHIP, sprintName !== null && 'text-ink')}
									aria-label="Sprint"
								>
									<IterationCwIcon class="size-3.5" />
									{sprintName ?? 'Backlog'}
								</DropdownMenu.Trigger>
								<DropdownMenu.Content align="start" class="w-52">
									<DropdownMenu.Item onSelect={() => (task.sprintId = null)}>
										Backlog
										{#if task.sprintId === null}<CheckIcon
												class="ml-auto size-3.5 text-lava2"
											/>{/if}
									</DropdownMenu.Item>
									{#if sprints.length > 0}<DropdownMenu.Separator />{/if}
									{#each sprints as sprint (sprint.id)}
										<DropdownMenu.Item onSelect={() => (task.sprintId = sprint.id)}>
											{sprint.name}
											{#if sprint.status === 'active'}
												<span class="rounded bg-lava/15 px-1 text-[10.5px] text-lava2">Active</span>
											{/if}
											{#if sprint.id === task.sprintId}<CheckIcon
													class="ml-auto size-3.5 text-lava2"
												/>{/if}
										</DropdownMenu.Item>
									{/each}
								</DropdownMenu.Content>
							</DropdownMenu.Root>
						{/if}
					{/if}
				</div>
				{#if errors.dates !== undefined}
					<p class="px-5 pb-2 text-[12px] text-bad">{errors.dates}</p>
				{/if}
			{:else}
				<div class="grid gap-1 px-5 pt-3">
					<div class="flex items-center gap-3">
						<span
							class="size-5 shrink-0 rounded-md"
							style={`background: ${epic.color}`}
							aria-hidden="true"
						></span>
						<input
							bind:this={nameInput}
							bind:value={epic.name}
							placeholder="Epic name"
							aria-label="Epic name"
							aria-invalid={errors.name !== undefined}
							maxlength={100}
							class={cn(bare, 'h-10 text-[22px] font-semibold')}
						/>
					</div>
					{#if errors.name !== undefined}<p class="text-[12px] text-bad">{errors.name}</p>{/if}
					<label class="mt-2 grid gap-1.5">
						<span class="text-[12px] font-medium text-ink2">What is this epic for?</span>
						<textarea
							bind:value={epic.description}
							rows={6}
							placeholder="The goal, the scope and when it is done… Markdown works"
							class="min-h-32 w-full resize-none rounded-lg border border-line bg-card2/45 px-3 py-2 text-[13.5px] leading-relaxed text-ink outline-none placeholder:text-ink3 focus-visible:border-lava"
						></textarea>
					</label>
				</div>
				<div class="grid gap-3 px-5 py-4">
					<div class="flex flex-wrap items-center gap-3">
						<span class="w-20 text-[12px] font-medium text-ink2">Colour</span>
						<div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Epic colour">
							{#each EPIC_COLORS as color (color)}
								<Button
									variant="ghost"
									size="icon-xs"
									role="radio"
									aria-checked={epic.color === color}
									aria-label={color}
									class="size-6 rounded-md p-0 ring-offset-2 ring-offset-panel hover:opacity-90 aria-checked:ring-2 aria-checked:ring-ink"
									style={`background: ${color}`}
									onclick={() => (epic.color = color)}
								></Button>
							{/each}
						</div>
					</div>
					<div class="flex flex-wrap items-center gap-3">
						<span class="w-20 text-[12px] font-medium text-ink2">Dates</span>
						<DateChip
							label="Start date"
							value={epic.startDate}
							onChange={(value: string | null) => (epic.startDate = value)}
						/>
						<span class="text-ink3">→</span>
						<DateChip
							label="Target date"
							value={epic.targetDate}
							invalid={errors.dates !== undefined}
							onChange={(value: string | null) => (epic.targetDate = value)}
						/>
					</div>
					{#if errors.dates !== undefined}<p class="text-[12px] text-bad">{errors.dates}</p>{/if}
				</div>
			{/if}

			<div class="flex items-center gap-2 border-t border-line2 bg-panel/60 px-5 py-3">
				<span class="text-[12px] text-ink3">
					{kind === 'task'
						? 'Quick add a title only with the “+ Task” row.'
						: 'Add tasks from their Epic field or the backlog.'}
				</span>
				<Button variant="ghost" size="sm" class="ml-auto" onclick={() => (open = false)}>
					Cancel
				</Button>
				<Button type="submit" size="sm" disabled={busy}>
					{#if busy}<Spinner /> Creating…{:else}{kind === 'task'
							? 'Create task'
							: 'Create epic'}{/if}
					<kbd class="ml-1 rounded bg-white/15 px-1 font-sans text-[10.5px]">⌘↵</kbd>
				</Button>
			</div>
		</form>
	</Dialog.Content>
</Dialog.Root>
