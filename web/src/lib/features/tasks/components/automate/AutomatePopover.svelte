<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import type {
		AutomationResponse,
		AutomationRunResponse,
		GroupMemberResponse,
		StatusResponse
	} from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { SkeletonRows } from '#lib/components/custom/skeleton-rows/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import {
		automationHref,
		automationsHref,
		newAutomationHref
	} from '#lib/features/automations/automation-links.js';
	import { AutomationList } from '#lib/features/automations/automation-list.svelte.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { hasReviewMessage, reviewStatus } from '../../automation-draft';
	import { describeAutomation } from '../../automation-text';

	// ClickUp's "Automate" (task page and sprint header): the list's automations at a glance (on/off,
	// delete, what each does), on a task its latest runs. Creating and editing happen on their own page.
	type Props = {
		groupId: string;
		statuses: readonly StatusResponse[];
		/** On a task page: show the runs on this task. */
		taskId?: string | null;
		/** In a sprint: new automations (and its Review message) start limited to this sprint. */
		sprintId?: string | null;
		/** On a task page in a sprint: its key, so "Set up" makes a Review message for this ticket. */
		taskKey?: string | null;
	};
	let { groupId, statuses, taskId = null, sprintId = null, taskKey = null }: Props = $props();
	/** The ticket a new Review message is for: only a sprint ticket (its rule names the sprint too). */
	const ticket = $derived(
		taskId !== null && taskKey !== null && sprintId !== null ? { id: taskId, key: taskKey } : null
	);

	const app = getAppProvider();
	const user = getUserProvider();
	const shell = getShellState();
	const canManage = $derived(user.can('statuses.manage'));
	const space = $derived(shell.spaceOf(groupId));
	const list = new AutomationList(app);
	let runs = $state<AutomationRunResponse[]>([]);
	let members = $state<GroupMemberResponse[]>([]);
	/** Until the first answer: rows of placeholders, not "No automations". */
	let loaded = $state(false);
	/** The automation whose delete is being confirmed in its row. */
	let confirming = $state<string | null>(null);
	const lookup = $derived({
		statuses: new Map(statuses.map((status) => [status.id, status.name])),
		sprints: new Map(shell.sprintsOf(groupId).map((sprint) => [sprint.id, sprint.name])),
		people: new Map(members.map((member) => [member.user_id, member.display_name]))
	});
	const reviewMissing = $derived(
		reviewStatus(statuses) !== null &&
			!hasReviewMessage(list.items, statuses, sprintId, ticket?.id ?? null)
	);
	const nameOf = (id: string) =>
		list.items.find((automation) => automation.id === id)?.name ?? 'Automation';
	const OUTCOME = { succeeded: 'text-ok', failed: 'text-bad', skipped: 'text-ink3' } as const;
	const time = new Intl.DateTimeFormat('en-US', {
		month: 'short',
		day: 'numeric',
		hour: 'numeric',
		minute: '2-digit'
	});

	async function load(): Promise<void> {
		try {
			const [automations, page, people] = await Promise.all([
				app.api.automations.list(groupId),
				taskId === null ? null : app.api.automations.ofTask(taskId, { limit: 10 }),
				app.api.groups.listGroupsMembers(groupId, { limit: 100 })
			]);

			list.hydrate(automations);
			runs = page?.items ?? [];
			members = people.items;
			loaded = true;
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not load the automations.'));
		}
	}

	async function remove(automation: AutomationResponse): Promise<void> {
		if (await list.remove(automation)) confirming = null;
	}
</script>

<Popover.Root
	onOpenChange={(open: boolean) => {
		confirming = null;
		if (open) void load();
	}}
>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="sm" {...props}><ZapIcon class="size-3.5" /> Automate</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content align="end" class="grid max-h-[70vh] w-[26rem] gap-2 overflow-y-auto p-3">
		<div class="flex items-center justify-between px-1">
			<h3 class="text-[13px] font-semibold text-ink">Automations in this list</h3>
			{#if canManage && space !== null}
				<Button
					variant="ghost"
					size="sm"
					href={newAutomationHref(space.id, { listId: groupId, sprintId })}
				>
					<PlusIcon class="size-3.5" /> Add
				</Button>
			{/if}
		</div>

		{#if !loaded}
			<SkeletonRows rows={3} class="rounded-md" />
		{:else}
			{#if reviewMissing}
				<div class="flex items-center gap-2.5 rounded-md border border-dashed border-line p-2">
					<Switch checked={false} disabled aria-label="Review message off" />
					<span class="grid min-w-0 flex-1 gap-0.5">
						<span class="flex items-center gap-1.5 text-[13px] text-ink2">
							<MessageSquareTextIcon class="size-3.5 text-lava2" /> Review message{ticket === null
								? ''
								: ` for ${ticket.key}`}
						</span>
						<span class="text-[12px] text-ink3">
							Off until you write the comment that tags the reviewer.
						</span>
					</span>
					{#if canManage && space !== null}
						<Button
							variant="secondary"
							size="sm"
							href={newAutomationHref(space.id, {
								listId: groupId,
								template: 'review',
								sprintId,
								task: ticket
							})}
						>
							Set up
						</Button>
					{/if}
				</div>
			{/if}

			{#each list.items as automation (automation.id)}
				<div class="group/row flex items-start gap-2.5 rounded-md p-2 hover:bg-hover/50">
					<Switch
						checked={automation.enabled}
						disabled={!canManage}
						aria-label={`${automation.name} ${automation.enabled ? 'on' : 'off'}`}
						onCheckedChange={(next: boolean) => void list.setEnabled(automation, next)}
						class="mt-0.5"
					/>
					{#if confirming === automation.id}
						<span class="flex min-w-0 flex-1 items-center gap-2">
							<span class="min-w-0 flex-1 truncate text-[12.5px] text-ink">
								Delete “{automation.name}”?
							</span>
							<Button variant="ghost" size="sm" onclick={() => (confirming = null)}>Cancel</Button>
							<Button
								variant="destructive"
								size="sm"
								disabled={list.removing.includes(automation.id)}
								onclick={() => void remove(automation)}
							>
								Delete
							</Button>
						</span>
					{:else}
						<a
							href={space === null ? undefined : automationHref(space.id, automation.id)}
							class="grid min-w-0 flex-1 gap-0.5"
						>
							<span class={cn('text-[13px] text-ink', !automation.enabled && 'text-ink3')}>
								{automation.name}
							</span>
							<span class="text-[12px] text-ink3">{describeAutomation(automation, lookup)}</span>
						</a>
						{#if canManage}
							<Button
								variant="ghost"
								size="icon-xs"
								class="text-ink3 opacity-0 group-hover/row:opacity-100 hover:text-bad focus-visible:opacity-100"
								aria-label={`Delete ${automation.name}`}
								onclick={() => (confirming = automation.id)}
							>
								<Trash2Icon />
							</Button>
						{/if}
					{/if}
				</div>
			{:else}
				{#if !reviewMissing}
					<p class="px-1 text-[12px] text-ink3">No automations in this list yet.</p>
				{/if}
			{/each}
		{/if}

		{#if runs.length > 0}
			<section class="grid gap-1 border-t border-line2 px-1 pt-3" aria-label="Runs on this task">
				<h3 class="text-[12px] font-semibold text-ink2">Ran on this task</h3>
				{#each runs as run (run.id)}
					<p class="flex items-center gap-2 text-[12px]">
						<span class={cn('capitalize', OUTCOME[run.outcome])}>{run.outcome}</span>
						<span class="min-w-0 flex-1 truncate text-ink2">{nameOf(run.automation_id)}</span>
						<span class="text-ink3 tnum">{time.format(new Date(run.started_at))}</span>
					</p>
				{/each}
			</section>
		{/if}

		{#if space !== null}
			<a
				href={automationsHref(space.id)}
				class="flex items-center justify-between rounded-md border-t border-line2 px-1 pt-2.5 text-[12.5px] text-lava2 hover:underline"
			>
				Manage all automations in {space.name}
				<ArrowRightIcon class="size-3.5" />
			</a>
		{/if}
	</Popover.Content>
</Popover.Root>
