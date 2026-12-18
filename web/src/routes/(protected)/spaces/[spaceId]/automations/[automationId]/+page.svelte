<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import { untrack } from 'svelte';
	import { goto, refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { toast } from 'svelte-sonner';
	import type { CreateAutomationRequest } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import AutomationTest from '#lib/features/automations/AutomationTest.svelte';
	import AutomationsHeader from '#lib/features/automations/AutomationsHeader.svelte';
	import DeleteAutomationDialog from '#lib/features/automations/DeleteAutomationDialog.svelte';
	import AutomationEditor from '#lib/features/automations/builder/AutomationEditor.svelte';
	import { automationsHref } from '#lib/features/automations/automation-links.js';
	import { AutomationList } from '#lib/features/automations/automation-list.svelte.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { draftFromAutomation } from '#lib/features/tasks/automation-draft.js';
	import { describeAutomation } from '#lib/features/tasks/automation-text.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// One automation as a page: edit it in the same builder, turn it on or off, delete it, see its runs.
	let { data }: PageProps = $props();
	const app = getAppProvider();
	const user = getUserProvider();
	const canManage = $derived(user.can('statuses.manage'));
	const list = new AutomationList(
		app,
		untrack(() => [data.automation])
	);
	const current = $derived(list.items[0] ?? data.automation);
	const members = $derived(data.members[data.automation.group_id] ?? []);
	const statuses = $derived(data.statuses[data.automation.group_id] ?? []);
	const draft = $derived(draftFromAutomation(data.automation, members));
	const taskKeys = $derived(new Map(Object.entries(data.taskKeys)));
	const lookup = $derived({
		tasks: taskKeys,
		statuses: new Map(statuses.map((status) => [status.id, status.name])),
		sprints: new Map(
			(data.lists.find((item) => item.id === data.automation.group_id)?.sprints ?? []).map(
				(sprint) => [sprint.id, sprint.name]
			)
		),
		people: new Map(members.map((member) => [member.user_id, member.display_name]))
	});
	/** "Runs per ticket": how often each ticket triggered it (runs come newest first). */
	const perTicket = $derived(
		[...Map.groupBy(data.runs, (run) => run.task_id).entries()].map(([taskId, runs]) => ({
			taskId,
			key: data.runKeys[taskId] ?? data.taskKeys[taskId] ?? 'Ticket',
			ran: runs.filter((run) => run.outcome === 'succeeded').length,
			skipped: runs.filter((run) => run.outcome === 'skipped').length,
			failed: runs.filter((run) => run.outcome === 'failed').length,
			last: runs[0]?.started_at ?? ''
		}))
	);
	let saving = $state(false);
	let confirming = $state(false);
	const OUTCOME = { succeeded: 'text-ok', failed: 'text-bad', skipped: 'text-ink3' } as const;
	const time = new Intl.DateTimeFormat('en-US', {
		month: 'short',
		day: 'numeric',
		hour: 'numeric',
		minute: '2-digit'
	});

	$effect(() => {
		const next = data.automation;

		untrack(() => list.hydrate([next]));
	});

	async function save(request: CreateAutomationRequest): Promise<void> {
		saving = true;
		try {
			await app.api.automations.update(data.automation.id, {
				name: request.name,
				trigger: request.trigger,
				actions: request.actions
			});
			toast.success('Automation saved');
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not save the automation.'));
		} finally {
			saving = false;
		}
	}

	async function remove(): Promise<void> {
		if (await list.remove(current)) {
			confirming = false;
			await refreshAll();
			await goto(automationsHref(data.space.id));
		}
	}
</script>

<svelte:head><title>{current.name} · Automations — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<AutomationsHeader space={data.space} current={current.name}>
		{#snippet actions()}
			<label class="flex items-center gap-2 text-[13px] text-ink2">
				<Switch
					checked={current.enabled}
					disabled={!canManage}
					onCheckedChange={(next: boolean) => void list.setEnabled(current, next)}
				/>
				{current.enabled ? 'On' : 'Off'}
			</label>
			{#if canManage}
				<Button variant="destructive" size="sm" onclick={() => (confirming = true)}>
					<Trash2Icon /> Delete
				</Button>
			{/if}
		{/snippet}
	</AutomationsHeader>
	<div class="min-h-0 flex-1 overflow-y-auto pb-16">
		{#if draft !== null && canManage}
			{#key data.automation.updated_at}
				<AutomationEditor
					lists={data.lists}
					statuses={data.statuses}
					members={data.members}
					listId={data.automation.group_id}
					initial={draft}
					automation={data.automation}
					{taskKeys}
					{saving}
					onSave={(_: string, request: CreateAutomationRequest) => void save(request)}
					onCancel={() => void goto(automationsHref(data.space.id))}
				/>
			{/key}
		{:else}
			<section class="mx-auto grid max-w-[1200px] gap-2 px-6 py-6">
				<Card.Root class="bg-panel px-4 text-[13px] text-ink ring-line">
					{describeAutomation(current, lookup)}
				</Card.Root>
				<p class="text-[12px] text-ink3">
					{canManage
						? 'This automation uses options the builder cannot show yet, so it can only be changed through the API.'
						: 'Only people who manage the list’s workflow can change automations.'}
				</p>
			</section>
		{/if}

		<section class="mx-auto mb-6 w-full max-w-[1200px] px-6" aria-label="Test">
			<AutomationTest automationId={data.automation.id} spaceId={data.space.id} {lookup} />
		</section>

		{#if perTicket.length > 0}
			<section
				class="mx-auto mb-6 grid w-full max-w-[1200px] gap-2 px-6"
				aria-label="Runs per ticket"
			>
				<h2 class="text-[13px] font-semibold text-ink">Runs per ticket</h2>
				<div class="overflow-hidden rounded-xl border border-line">
					<div
						class="grid grid-cols-[minmax(0,1fr)_96px_96px_96px_140px] items-center border-b border-line2 bg-panel px-4 py-2 text-[12px] text-ink3"
					>
						<span>Ticket</span><span>Ran</span><span>Skipped</span><span>Failed</span><span>
							Last run
						</span>
					</div>
					{#each perTicket as row (row.taskId)}
						<div
							class="grid h-[42px] grid-cols-[minmax(0,1fr)_96px_96px_96px_140px] items-center border-b border-line2 px-4 text-[13px] last:border-b-0 hover:bg-hover/40"
						>
							<a
								href={resolve('/(protected)/tasks/[taskId]', { taskId: row.taskId })}
								class="font-mono text-[12px] text-lava2 hover:underline"
							>
								{row.key}
							</a>
							<span class="text-ok tnum">{row.ran}×</span>
							<span class="text-ink3 tnum">{row.skipped}</span>
							<span class={cn('tnum', row.failed > 0 ? 'text-bad' : 'text-ink3')}>
								{row.failed}
							</span>
							<span class="text-ink3 tnum">{time.format(new Date(row.last))}</span>
						</div>
					{/each}
				</div>
			</section>
		{/if}

		<section class="mx-auto grid w-full max-w-[1200px] gap-2 px-6" aria-label="Runs">
			<h2 class="text-[13px] font-semibold text-ink">Recent runs</h2>
			<div class="overflow-hidden rounded-xl border border-line">
				<div
					class="grid grid-cols-[96px_minmax(0,1fr)_140px_96px] items-center border-b border-line2 bg-panel px-4 py-2 text-[12px] text-ink3"
				>
					<span>Outcome</span><span>Details</span><span>When</span><span></span>
				</div>
				{#each data.runs as run (run.id)}
					<div
						class="grid h-[42px] grid-cols-[96px_minmax(0,1fr)_140px_96px] items-center border-b border-line2 px-4 text-[13px] last:border-b-0 hover:bg-hover/40"
					>
						<span class={cn('capitalize', OUTCOME[run.outcome])}>{run.outcome}</span>
						<span class="truncate text-ink2">
							{run.error ?? (run.chain_depth > 0 ? 'Started by another automation' : '—')}
						</span>
						<span class="text-ink3 tnum">{time.format(new Date(run.started_at))}</span>
						<a
							href={resolve('/(protected)/tasks/[taskId]', { taskId: run.task_id })}
							class="flex items-center gap-1 justify-self-end text-[12.5px] text-lava2 hover:underline"
						>
							Open task <ExternalLinkIcon class="size-3" />
						</a>
					</div>
				{:else}
					<p class="px-4 py-8 text-center text-[13px] text-ink3">It has not run yet.</p>
				{/each}
			</div>
		</section>
	</div>
</div>

<DeleteAutomationDialog
	automation={confirming ? current : null}
	busy={list.removing.includes(current.id)}
	onConfirm={() => void remove()}
	onCancel={() => (confirming = false)}
/>
