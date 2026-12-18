<script lang="ts">
	import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import UserIcon from '@lucide/svelte/icons/user';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import {
		addMonths,
		capacityGrid,
		formatHours,
		loadTone,
		monthLabel,
		monthName,
		monthRange,
		type CapacityCell
	} from '../planning';
	import type { PlanningState } from '../planning-state.svelte';

	// Capacity (ClickUp "Workload" by month): per member and month, the estimates of the planned
	// tasks they are assigned to against what they can work that month.
	type Props = { planning: PlanningState; currentMonth: string };
	let { planning, currentMonth }: Props = $props();

	const SHOWN = 6;
	const user = getUserProvider();
	let start = $state('');
	const from = $derived(start === '' ? currentMonth : start);
	const months = $derived(monthRange(from, SHOWN));
	const grid = $derived(capacityGrid(planning.items, planning.members, months));
	const columns = $derived(`repeat(${String(SHOWN)}, minmax(170px, 1fr))`);
	let drafts = $state<Record<string, string>>({});

	const empty: CapacityCell = { capacity: 0, planned: 0, tasks: 0 };
	const cellOf = (person: string | null, month: string) => grid.get(person)?.get(month) ?? empty;
	const percent = (cell: CapacityCell) =>
		cell.capacity <= 0 ? 0 : Math.round((cell.planned / cell.capacity) * 100);
	const fill = (cell: CapacityCell) =>
		cell.capacity <= 0 ? 0 : Math.min(100, (cell.planned / cell.capacity) * 100);
	const toneClass = {
		empty: 'bg-card2 text-ink3',
		ok: 'bg-ok/15 text-ink',
		high: 'bg-warn/20 text-ink',
		over: 'bg-bad/25 text-ink'
	} as const;
	const barClass = {
		empty: 'bg-transparent',
		ok: 'bg-ok/45',
		high: 'bg-warn/50',
		over: 'bg-bad/60'
	} as const;

	async function saveCapacity(userId: string): Promise<void> {
		const hours = Number((drafts[userId] ?? '').replace(',', '.'));

		if (Number.isNaN(hours) || hours < 0 || hours > 168) {
			toast.error('Enter the hours per week, from 0 to 168.');

			return;
		}
		try {
			await planning.setCapacity(userId, Math.round(hours * 60));
			toast.success('Capacity saved');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not change the capacity.'));
		}
	}
</script>

<div class="flex min-h-0 flex-1 flex-col">
	<div class="flex items-center gap-2 px-6 py-3 text-[13px]">
		<Button variant="outline" size="sm" onclick={() => (start = currentMonth)}>Today</Button>
		<Button
			variant="ghost"
			size="icon-sm"
			aria-label="Earlier months"
			onclick={() => (start = addMonths(from, -1))}
		>
			<ChevronLeftIcon />
		</Button>
		<Button
			variant="ghost"
			size="icon-sm"
			aria-label="Later months"
			onclick={() => (start = addMonths(from, 1))}
		>
			<ChevronRightIcon />
		</Button>
		<span class="text-ink2 tnum">
			{monthLabel(from, 'short')} – {monthLabel(addMonths(from, SHOWN - 1), 'short')}
		</span>
		<span class="ml-auto text-[12px] text-ink3">
			Time estimates of planned tasks, split over their assignees · capacity = workdays × weekly
			hours / 5
		</span>
	</div>

	<div class="min-h-0 flex-1 overflow-auto px-6 pb-6">
		<div
			role="table"
			aria-label="Capacity per member and month"
			class="grid min-w-max rounded-lg border border-line bg-panel"
			style={`grid-template-columns: 300px ${columns}`}
		>
			<div
				role="columnheader"
				class="sticky top-0 left-0 z-30 rounded-tl-lg border-r border-b border-line2 bg-panel px-4 py-2.5 text-[12px] text-ink3"
			>
				Member
			</div>
			{#each months as month (month)}
				<div
					role="columnheader"
					class={cn(
						'sticky top-0 z-20 border-b border-l border-line2 bg-panel px-3 py-2.5 text-[13px] font-semibold text-ink',
						month === currentMonth &&
							'text-lava2 shadow-[inset_0_0_0_999px_color-mix(in_oklch,var(--color-lava)_10%,transparent)]'
					)}
				>
					{monthName(month)}
					{#if month.slice(0, 4) !== currentMonth.slice(0, 4) || month === from}
						<span class="font-normal text-ink3"> {month.slice(0, 4)}</span>
					{/if}
				</div>
			{/each}

			{#each planning.members as member (member.user_id)}
				{@const now = cellOf(member.user_id, currentMonth)}
				<div
					role="cell"
					class="sticky left-0 z-10 flex h-14 items-center gap-2.5 border-r border-b border-line2 bg-panel px-4"
				>
					<UserAvatar userId={member.user_id} name={member.display_name} size="sm" />
					<span class="min-w-0 flex-1 truncate text-[13.5px] text-ink">{member.display_name}</span>
					<Popover.Root
						onOpenChange={(open: boolean) => {
							if (open)
								drafts = {
									...drafts,
									[member.user_id]: String(member.weekly_capacity_minutes / 60)
								};
						}}
					>
						<Popover.Trigger
							class="rounded-md bg-ok/15 px-2 py-0.5 text-[12px] text-ink tnum hover:bg-ok/25"
							aria-label={`Capacity of ${member.display_name}`}
						>
							{formatHours(now.planned)}/{formatHours(now.capacity)}
						</Popover.Trigger>
						<Popover.Content class="w-64" align="end">
							<form
								class="flex flex-col gap-2"
								onsubmit={(event) => {
									event.preventDefault();
									void saveCapacity(member.user_id);
								}}
							>
								<label class="text-[12.5px] text-ink2" for={`capacity-${member.user_id}`}>
									Hours per week for {member.display_name}
								</label>
								<input
									id={`capacity-${member.user_id}`}
									inputmode="decimal"
									disabled={!user.can('workspaces.manage')}
									value={drafts[member.user_id] ?? ''}
									oninput={(event) =>
										(drafts = { ...drafts, [member.user_id]: event.currentTarget.value })}
									class="h-8 rounded-md border border-line bg-app px-2 text-[13px] text-ink tnum outline-none focus:border-lava2"
								/>
								{#if user.can('workspaces.manage')}
									<Button type="submit" size="sm">Save</Button>
								{:else}
									<p class="text-[12px] text-ink3">Only workspace managers change capacity.</p>
								{/if}
							</form>
						</Popover.Content>
					</Popover.Root>
				</div>
				{#each months as month (month)}
					{@const cell = cellOf(member.user_id, month)}
					{@const tone = loadTone(cell.planned, cell.capacity)}
					<div role="cell" class="border-b border-l border-line2 p-1.5">
						<div
							class={cn(
								'relative flex h-full items-center overflow-hidden rounded-md',
								toneClass[tone]
							)}
							title={`${String(cell.tasks)} tasks`}
						>
							<span
								class={cn('absolute inset-y-0 left-0', barClass[tone])}
								style={`width: ${String(fill(cell))}%`}
							></span>
							<span class="relative px-2.5 text-[13px] font-semibold tnum">{percent(cell)}%</span>
							<span class="relative ml-auto px-2.5 text-[12px] text-ink2 tnum">
								{formatHours(cell.planned)}/{formatHours(cell.capacity)}
							</span>
						</div>
					</div>
				{/each}
			{/each}

			<div
				role="cell"
				class="sticky left-0 z-10 flex h-14 items-center gap-2.5 rounded-bl-lg border-r border-line2 bg-panel px-4"
			>
				<span
					class="flex size-6 items-center justify-center rounded-full border border-dashed border-line text-ink3"
				>
					<UserIcon class="size-3.5" />
				</span>
				<span class="text-[13.5px] text-ink">Unassigned</span>
			</div>
			{#each months as month (month)}
				{@const cell = cellOf(null, month)}
				<div role="cell" class="border-l border-line2 p-1.5">
					<div class="flex h-full items-center rounded-md bg-card2 text-[13px] tnum">
						<span class="px-2.5 font-semibold text-ink">{formatHours(cell.planned)}</span>
						<span class="ml-auto px-2.5 text-[12px] text-ink3">
							{cell.tasks}
							{cell.tasks === 1 ? 'task' : 'tasks'}
						</span>
					</div>
				</div>
			{/each}
		</div>
	</div>
</div>
