<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import IterationCcwIcon from '@lucide/svelte/icons/iteration-ccw';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import { untrack } from 'svelte';
	import type {
		AutomationResponse,
		CreateAutomationRequest,
		GroupMemberResponse,
		StatusResponse
	} from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import type { ListNode } from '#lib/features/sprints/space-tree.js';
	import {
		AUTOMATION_TEMPLATES,
		buildAutomation,
		draftFromTemplate,
		DRAFT_TRIGGERS,
		newStep,
		scopedName,
		stepReady,
		type AutomationDraft,
		type DraftStep,
		type TemplateId
	} from '#lib/features/tasks/automation-draft.js';
	import { describeAutomation } from '#lib/features/tasks/automation-text.js';
	import { cn } from '#lib/utils.js';
	import StatusChips from './StatusChips.svelte';
	import StepEditor from './StepEditor.svelte';
	import TicketPicker from './TicketPicker.svelte';
	import { chipClass } from './chip';

	// The full-page "When … Then …" builder (ClickUp's automation editor): the rule on the left,
	// a live summary, what is still missing and the templates on the right.
	type Props = {
		lists: readonly ListNode[];
		statuses: Readonly<Record<string, readonly StatusResponse[]>>;
		members: Readonly<Record<string, readonly GroupMemberResponse[]>>;
		listId: string;
		initial: AutomationDraft;
		/** Set when editing: the list cannot change and there is no "turn on" switch here. */
		automation?: AutomationResponse | null;
		/** Keys of tickets the rule names ("WEB-12"), for tickets no longer in the sprint. */
		taskKeys?: ReadonlyMap<string, string>;
		saving: boolean;
		onSave: (listId: string, request: CreateAutomationRequest) => void;
		onCancel: () => void;
	};
	let {
		lists,
		statuses,
		members,
		listId: initialList,
		initial,
		automation = null,
		taskKeys = new Map(),
		saving,
		onSave,
		onCancel
	}: Props = $props();

	let listId = $state(untrack(() => initialList));
	let draft = $state<AutomationDraft>(untrack(() => initial));
	/** Keys of the tickets the rule names, for its summary and name. */
	let ticketKeys = $state<ReadonlyMap<string, string>>(untrack(() => new Map(taskKeys)));
	/** A new rule's name follows its scope ("Review message · WEB-12") until the user types one. */
	let autoName = $state(untrack(() => automation === null && initial.name !== ''));
	let baseName = $state(untrack(() => initial.name.split(' · ')[0] ?? initial.name));
	let enabled = $state(true);
	const editing = $derived(automation !== null);
	const listStatuses = $derived(statuses[listId] ?? []);
	const listMembers = $derived(members[listId] ?? []);
	const listSprints = $derived(lists.find((list) => list.id === listId)?.sprints ?? []);
	/** Planned and active sprints to pick from, plus the picked one even if it has ended. */
	const sprintOptions = $derived(
		listSprints.filter(
			(sprint) => sprint.status !== 'completed' || sprint.id === (draft.sprintId ?? null)
		)
	);
	const request = $derived(buildAutomation(draft));
	const lookup = $derived({
		statuses: new Map(listStatuses.map((status) => [status.id, status.name])),
		sprints: new Map(listSprints.map((sprint) => [sprint.id, sprint.name])),
		tasks: ticketKeys,
		people: new Map(listMembers.map((member) => [member.user_id, member.display_name]))
	});
	const missing = $derived(
		[
			draft.name.trim() === '' && 'Give it a name',
			...draft.steps.map((step, index) => !stepReady(step) && stepHint(step, index))
		].filter((item): item is string => typeof item === 'string')
	);

	function stepHint(step: DraftStep, index: number): string {
		const where = draft.steps.length > 1 ? ` (action ${String(index + 1)})` : '';

		switch (step.action) {
			case 'post_comment':
				return `Write the comment${where}`;
			case 'add_assignee':
				return `Pick who to assign${where}`;
			case 'set_status':
				return `Pick the status${where}`;
			default:
				return `Fill in the text${where}`;
		}
	}

	function pickList(next: string): void {
		if (next === listId) return;
		listId = next;
		// Statuses and people belong to a list: drop the ones picked for the old list.
		draft = {
			...draft,
			triggerStatusId: null,
			sprintId: null,
			taskIds: [],
			steps: draft.steps.map((step) => ({ ...step, statusId: null, people: [] }))
		};
	}

	function applyTemplate(id: TemplateId): void {
		draft = draftFromTemplate(id, listStatuses);
		baseName = draft.name;
		autoName = true;
	}

	/** Sets the sprint and tickets, renaming the rule after them while the name is automatic. */
	function scope(sprintId: string | null, taskIds: string[], keys = ticketKeys): void {
		ticketKeys = keys;
		const sprintName = listSprints.find((sprint) => sprint.id === sprintId)?.name ?? null;
		const name = autoName
			? scopedName(
					baseName,
					sprintName,
					taskIds.map((id) => keys.get(id) ?? 'ticket')
				)
			: draft.name;

		draft = { ...draft, sprintId, taskIds, name };
	}

	/** Applies a change to the step as it is now in the draft (not as the caller last saw it). */
	function patchStep(key: string, patch: Partial<DraftStep>): void {
		draft = {
			...draft,
			steps: draft.steps.map((item) => (item.key === key ? { ...item, ...patch } : item))
		};
	}

	function save(): void {
		if (request !== null) onSave(listId, { ...request, enabled });
	}
</script>

<form
	class="mx-auto grid w-full max-w-[1200px] gap-6 px-6 py-6 xl:grid-cols-[minmax(0,1fr)_320px]"
	onsubmit={(event) => {
		event.preventDefault();
		save();
	}}
>
	<div class="grid content-start gap-4">
		<div class="grid gap-3 rounded-xl border border-line bg-panel px-4 py-4">
			<label class="grid gap-1.5">
				<span class="text-[12px] font-medium text-ink2">Name</span>
				<Input
					bind:value={
						() => draft.name,
						(name: string) => {
							autoName = false;
							draft = { ...draft, name };
						}
					}
					maxlength={100}
					placeholder="e.g. Review message"
					class="h-9 text-[14px] font-medium"
				/>
			</label>
			<div class="grid gap-1.5">
				<span class="text-[12px] font-medium text-ink2">List</span>
				{#if editing}
					<p class="text-[13px] text-ink">
						{lists.find((list) => list.id === listId)?.name ?? 'List'}
					</p>
				{:else}
					<Select.Root type="single" value={listId} onValueChange={pickList}>
						<Select.Trigger class="h-8 w-full max-w-72 text-[13px]" aria-label="List">
							{lists.find((list) => list.id === listId)?.name ?? 'Pick a list'}
						</Select.Trigger>
						<Select.Content>
							{#each lists as list (list.id)}
								<Select.Item value={list.id} label={list.name}>{list.name}</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				{/if}
			</div>
		</div>

		<section class="rounded-xl border border-line bg-panel" aria-label="Trigger">
			<header class="flex items-center gap-2 border-b border-line2 px-4 py-2.5">
				<span class="flex size-6 items-center justify-center rounded-md bg-lava/15 text-lava2">
					<ZapIcon class="size-3.5" />
				</span>
				<span class="text-[11px] font-semibold tracking-[0.06em] text-ink3 uppercase">When</span>
			</header>
			<div class="grid gap-3 px-4 py-3.5">
				<div class="flex flex-wrap gap-1.5" role="group" aria-label="Trigger">
					{#each DRAFT_TRIGGERS as option (option.kind)}
						<Button
							variant="ghost"
							aria-pressed={draft.trigger === option.kind}
							class={chipClass(draft.trigger === option.kind)}
							onclick={() => (draft = { ...draft, trigger: option.kind })}
						>
							{option.label}
						</Button>
					{/each}
				</div>
				{#if draft.trigger === 'status_changed'}
					<div class="grid gap-1.5">
						<span class="text-[12px] text-ink3">to</span>
						<StatusChips
							statuses={listStatuses}
							selected={draft.triggerStatusId}
							any
							onPick={(id: string | null) => (draft = { ...draft, triggerStatusId: id })}
						/>
					</div>
				{/if}
				<div class="grid gap-1.5 border-t border-line2 pt-3">
					<span class="text-[12px] text-ink3">
						Only for tickets in · pick a sprint, then its tickets, so each ticket can tag its own
						reviewer
					</span>
					<div class="flex flex-wrap gap-1.5" role="group" aria-label="Sprint">
						<Button
							variant="ghost"
							aria-pressed={(draft.sprintId ?? null) === null}
							class={chipClass((draft.sprintId ?? null) === null)}
							onclick={() => scope(null, [])}
						>
							Any sprint or backlog
						</Button>
						{#each sprintOptions as sprint (sprint.id)}
							<Button
								variant="ghost"
								aria-pressed={draft.sprintId === sprint.id}
								class={chipClass(draft.sprintId === sprint.id)}
								onclick={() => {
									if (draft.sprintId !== sprint.id) scope(sprint.id, []);
								}}
							>
								<IterationCcwIcon class="size-3.5" />{sprint.name}
								{#if sprint.status === 'active'}
									<span class="text-[11px] text-ok">Current</span>
								{/if}
							</Button>
						{/each}
					</div>
					{#if draft.sprintId !== null && draft.sprintId !== undefined}
						<TicketPicker
							{listId}
							sprintId={draft.sprintId}
							statuses={listStatuses}
							selected={draft.taskIds ?? []}
							known={taskKeys}
							onChange={(ids: string[], keys: ReadonlyMap<string, string>) =>
								scope(draft.sprintId ?? null, ids, keys)}
						/>
					{/if}
				</div>
				<label class="flex items-center justify-between gap-3 border-t border-line2 pt-3">
					<span class="grid gap-0.5">
						<span class="text-[13px] text-ink">Run once per ticket</span>
						<span class="text-[12px] text-ink3">
							A ticket that comes back to this point is not handled again; the runs show how often
							each ticket triggered it.
						</span>
					</span>
					<Switch
						checked={draft.oncePerTask === true}
						aria-label="Run once per ticket"
						onCheckedChange={(on: boolean) => (draft = { ...draft, oncePerTask: on })}
					/>
				</label>
			</div>
		</section>

		{#each draft.steps as step, index (step.key)}
			<div class="flex justify-center text-ink3" aria-hidden="true">
				<ArrowDownIcon class="size-4" />
			</div>
			<StepEditor
				{step}
				first={index === 0}
				statuses={listStatuses}
				members={listMembers}
				onChange={(patch: Partial<DraftStep>) => patchStep(step.key, patch)}
				onRemove={draft.steps.length === 1
					? null
					: () => (draft = { ...draft, steps: draft.steps.filter((_, at) => at !== index) })}
			/>
		{/each}
		<Button
			variant="ghost"
			class="h-9 border border-dashed border-line text-[13px] text-ink2"
			disabled={draft.steps.length >= 10}
			onclick={() => (draft = { ...draft, steps: [...draft.steps, newStep('set_priority')] })}
		>
			<PlusIcon /> Add action
		</Button>
	</div>

	<aside class="grid content-start gap-4 xl:sticky xl:top-4">
		<Card.Root class="gap-3 bg-card2 px-4 ring-line" aria-label="Summary">
			<h2 class="text-[13px] font-semibold text-ink">Summary</h2>
			{#if request === null}
				<ul class="grid gap-1.5">
					{#each missing as item (item)}
						<li class="flex items-center gap-2 text-[12.5px] text-ink2">
							<CircleDashedIcon class="size-3.5 text-warn" />{item}
						</li>
					{/each}
				</ul>
			{:else}
				<p class="flex gap-2 text-[13px] leading-5 text-ink">
					<CircleCheckIcon class="mt-0.5 size-3.5 shrink-0 text-ok" />
					{describeAutomation(request, lookup)}
				</p>
			{/if}
			{#if !editing}
				<label class="flex items-center justify-between gap-3 border-t border-line2 pt-3">
					<span class="grid gap-0.5">
						<span class="text-[13px] text-ink">Turn on when saved</span>
						<span class="text-[12px] text-ink3">Off keeps it saved without running.</span>
					</span>
					<Switch bind:checked={enabled} aria-label="Turn on when saved" />
				</label>
			{/if}
			<div class="flex justify-end gap-2 border-t border-line2 pt-3">
				<Button variant="ghost" size="sm" onclick={onCancel}>Cancel</Button>
				<Button type="submit" size="sm" disabled={request === null || saving}>
					{editing ? 'Save changes' : 'Create automation'}
				</Button>
			</div>
		</Card.Root>

		{#if !editing}
			<section class="grid gap-2" aria-label="Templates">
				<h2 class="px-1 text-[11px] font-semibold tracking-[0.06em] text-ink3 uppercase">
					Start from a template
				</h2>
				{#each AUTOMATION_TEMPLATES as template (template.id)}
					<Button
						variant="ghost"
						class={cn(
							'h-auto flex-col items-start gap-0.5 rounded-lg border border-line bg-panel px-3 py-2.5 text-left whitespace-normal',
							draft.name === template.title && 'border-lava/50 bg-lava/10'
						)}
						onclick={() => applyTemplate(template.id)}
					>
						<span class="text-[13px] font-medium text-ink">{template.title}</span>
						<span class="text-[12px] font-normal text-ink3">{template.description}</span>
					</Button>
				{/each}
			</section>
		{/if}
	</aside>
</form>
