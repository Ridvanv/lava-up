<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import LayoutTemplateIcon from '@lucide/svelte/icons/layout-template';
	import ListIcon from '@lucide/svelte/icons/list';
	import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import { untrack } from 'svelte';
	import type { AutomationResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import AutomationRow from '#lib/features/automations/AutomationRow.svelte';
	import AutomationsHeader from '#lib/features/automations/AutomationsHeader.svelte';
	import DeleteAutomationDialog from '#lib/features/automations/DeleteAutomationDialog.svelte';
	import { newAutomationHref } from '#lib/features/automations/automation-links.js';
	import { AutomationList } from '#lib/features/automations/automation-list.svelte.js';
	import { AUTOMATION_GRID } from '#lib/features/automations/grid.js';
	import {
		AUTOMATION_TEMPLATES,
		hasReviewMessage,
		reviewStatus
	} from '#lib/features/tasks/automation-draft.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import type { PageProps } from './$types';

	// ClickUp's automation manager for a space, in Lava Up's dark theme: every list's automations
	// grouped by list (on/off, open to edit, delete), the standard "Review message" and templates.
	let { data }: PageProps = $props();
	const user = getUserProvider();
	const canManage = $derived(user.can('statuses.manage'));
	const list = new AutomationList(
		getAppProvider(),
		untrack(() => data.automations)
	);
	let tab = $state<'manage' | 'templates'>('manage');
	let query = $state('');
	let listFilter = $state<string | null>(null);
	let deleting = $state<AutomationResponse | null>(null);

	$effect(() => {
		const next = data.automations;

		untrack(() => list.hydrate(next));
	});

	const shownLists = $derived(
		data.lists.filter((item) => listFilter === null || item.id === listFilter)
	);
	const taskKeys = $derived(new Map(Object.entries(data.taskKeys)));
	const lookupFor = (listId: string) => ({
		tasks: taskKeys,
		statuses: new Map((data.statuses[listId] ?? []).map((status) => [status.id, status.name])),
		sprints: new Map(
			(data.lists.find((item) => item.id === listId)?.sprints ?? []).map((sprint) => [
				sprint.id,
				sprint.name
			])
		),
		people: new Map(
			(data.members[listId] ?? []).map((member) => [member.user_id, member.display_name])
		)
	});
	const groups = $derived(
		shownLists.map((item) => {
			const all = list.items.filter((automation) => automation.group_id === item.id);
			const needle = query.trim().toLowerCase();

			return {
				list: item,
				all,
				rows: all.filter((automation) => automation.name.toLowerCase().includes(needle)),
				// The standard "Review message" stays off until someone writes its comment.
				reviewMissing:
					reviewStatus(data.statuses[item.id] ?? []) !== null &&
					!hasReviewMessage(all, data.statuses[item.id] ?? [])
			};
		})
	);
	const total = $derived(list.items.length);
	const templateList = $derived(listFilter ?? data.lists[0]?.id ?? null);
	const tabClass =
		'flex h-10 items-center gap-1.5 px-2.5 text-[13.5px] text-ink2 hover:text-ink aria-[current=page]:font-medium aria-[current=page]:text-ink aria-[current=page]:shadow-[inset_0_-2px_0_var(--color-lava2)]';
</script>

<svelte:head><title>{data.space.name} · Automations — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<AutomationsHeader space={data.space}>
		{#snippet actions()}
			{#if canManage}
				<Button size="sm" href={newAutomationHref(data.space.id, { listId: listFilter })}>
					<PlusIcon /> Add automation
				</Button>
			{/if}
		{/snippet}
	</AutomationsHeader>
	<nav
		aria-label="Automation views"
		class="flex shrink-0 items-center gap-1 border-b border-line2 px-6"
	>
		<Button
			variant="ghost"
			class={cn(tabClass, 'rounded-none hover:bg-transparent')}
			aria-current={tab === 'manage' ? 'page' : undefined}
			onclick={() => (tab = 'manage')}
		>
			<ZapIcon class="size-4" /> Manage
			<span class="rounded bg-hover px-1.5 text-[11px] text-ink2 tnum">{total}</span>
		</Button>
		<Button
			variant="ghost"
			class={cn(tabClass, 'rounded-none hover:bg-transparent')}
			aria-current={tab === 'templates' ? 'page' : undefined}
			onclick={() => (tab = 'templates')}
		>
			<LayoutTemplateIcon class="size-4" /> Templates
		</Button>
	</nav>

	<div class="flex shrink-0 flex-wrap items-center gap-2 border-b border-line2 px-6 py-2">
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				class="flex h-7 items-center gap-1.5 rounded-md bg-lava/15 px-2.5 text-[12.5px] font-medium text-lava2 hover:bg-lava/20"
			>
				<ListIcon class="size-3.5" />
				{data.lists.find((item) => item.id === listFilter)?.name ?? 'All lists'}
				<ChevronDownIcon class="size-3.5" />
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="w-56">
				<DropdownMenu.RadioGroup value={listFilter ?? 'all'}>
					<DropdownMenu.RadioItem value="all" onSelect={() => (listFilter = null)}>
						All lists
					</DropdownMenu.RadioItem>
					<DropdownMenu.Separator />
					{#each data.lists as item (item.id)}
						<DropdownMenu.RadioItem value={item.id} onSelect={() => (listFilter = item.id)}>
							{item.name}
						</DropdownMenu.RadioItem>
					{/each}
				</DropdownMenu.RadioGroup>
			</DropdownMenu.Content>
		</DropdownMenu.Root>
		{#if tab === 'manage'}
			<label
				class="ml-auto flex h-7 w-56 items-center gap-2 rounded-md border border-line bg-app px-2.5 text-ink3"
			>
				<SearchIcon class="size-3.5" />
				<span class="sr-only">Search automations</span>
				<input
					bind:value={query}
					placeholder="Search automations"
					class="w-full bg-transparent text-[12.5px] text-ink outline-none placeholder:text-ink3"
				/>
			</label>
		{/if}
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto px-6 py-4 pb-24">
		{#if tab === 'manage'}
			<div class="grid gap-5">
				{#each groups as group (group.list.id)}
					<section class="grid gap-2" aria-label={group.list.name}>
						<h2 class="flex items-center gap-2 text-[13px]">
							<span class="rounded-md bg-hover px-2 py-0.5 font-medium text-ink">
								{group.list.name}
							</span>
							<span class="text-ink3 tnum">{group.all.length}</span>
						</h2>
						<div class="overflow-hidden rounded-xl border border-line">
							<div
								class={cn(
									AUTOMATION_GRID,
									'border-b border-line2 bg-panel py-2 text-[12px] text-ink3'
								)}
							>
								<span></span><span>Automation</span><span>State</span><span>Updated</span><span
								></span>
							</div>
							{#if group.reviewMissing && query.trim() === ''}
								<div
									class={cn(
										AUTOMATION_GRID,
										'min-h-[52px] border-b border-line2 py-2 text-[13px] last:border-b-0'
									)}
								>
									<Switch checked={false} disabled aria-label="Review message off" />
									<span class="grid min-w-0 gap-0.5">
										<span class="flex items-center gap-2 font-medium text-ink2">
											<MessageSquareTextIcon class="size-3.5 text-lava2" /> Review message
											<span class="rounded bg-lava/15 px-1.5 text-[11px] font-normal text-lava2">
												Standard
											</span>
										</span>
										<span class="truncate text-[12px] text-ink3">
											When status changes to {reviewStatus(data.statuses[group.list.id] ?? [])
												?.name} → comment and tag the reviewer. Write the comment to turn it on.
										</span>
									</span>
									<span class="text-[12px] text-ink3">Off</span>
									<span class="col-span-2 justify-self-end">
										{#if canManage}
											<Button
												variant="secondary"
												size="sm"
												href={newAutomationHref(data.space.id, {
													listId: group.list.id,
													template: 'review'
												})}
											>
												Set up
											</Button>
										{/if}
									</span>
								</div>
							{/if}
							{#each group.rows as automation (automation.id)}
								<AutomationRow
									spaceId={data.space.id}
									{automation}
									lookup={lookupFor(group.list.id)}
									{canManage}
									onToggle={(enabled: boolean) => void list.setEnabled(automation, enabled)}
									onDelete={() => (deleting = automation)}
								/>
							{:else}
								{#if !group.reviewMissing || query.trim() !== ''}
									<p class="px-4 py-6 text-center text-[12.5px] text-ink3">
										{query.trim() === ''
											? 'No automations in this list yet.'
											: 'No automation matches.'}
									</p>
								{/if}
							{/each}
						</div>
					</section>
				{:else}
					<p class="py-10 text-center text-[13px] text-ink3">This space has no lists yet.</p>
				{/each}
			</div>
		{:else}
			<div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
				{#each AUTOMATION_TEMPLATES as template (template.id)}
					<Card.Root class="justify-between gap-3 bg-panel px-4 ring-line">
						<div class="grid gap-1">
							<h3 class="flex items-center gap-2 text-[13.5px] font-semibold text-ink">
								<ZapIcon class="size-3.5 text-lava2" />{template.title}
							</h3>
							<p class="text-[12.5px] text-ink3">{template.description}</p>
						</div>
						{#if canManage && templateList !== null}
							<Button
								variant="secondary"
								size="sm"
								class="justify-self-start"
								href={newAutomationHref(data.space.id, {
									listId: templateList,
									template: template.id
								})}
							>
								Use template
							</Button>
						{/if}
					</Card.Root>
				{/each}
			</div>
		{/if}
	</div>
</div>

<DeleteAutomationDialog
	automation={deleting}
	busy={deleting !== null && list.removing.includes(deleting.id)}
	onConfirm={(automation: AutomationResponse) => {
		void list.remove(automation).then((gone) => {
			if (gone) deleting = null;
		});
	}}
	onCancel={() => (deleting = null)}
/>
