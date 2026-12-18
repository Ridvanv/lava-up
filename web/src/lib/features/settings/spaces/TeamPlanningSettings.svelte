<script lang="ts">
	import CalendarRangeIcon from '@lucide/svelte/icons/calendar-range';
	import CalendarClockIcon from '@lucide/svelte/icons/calendar-clock';
	import Settings2Icon from '@lucide/svelte/icons/settings-2';
	import type { PlanningMemberResponse } from '@lavaup/sdk/rest';
	import { resolve } from '$app/paths';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import {
		formatHours,
		monthCapacity,
		monthLabel,
		monthRange,
		monthOf,
		teamCapacity,
		workingDays
	} from '#lib/features/planning/planning.js';
	import SettingsCard from '../SettingsCard.svelte';

	type Props = {
		spaceId: string;
		planningGroupId: string;
		members: readonly PlanningMemberResponse[];
	};
	let { spaceId, planningGroupId, members }: Props = $props();

	const months = monthRange(monthOf(new Date().toISOString().slice(0, 10)), 3);
	const rows = $derived(
		[...members].sort((left, right) => left.display_name.localeCompare(right.display_name))
	);
	const WEEKDAYS = ['M', 'T', 'W', 'T', 'F', 'S', 'S'] as const;
</script>

<SettingsCard
	title="Planning and capacity"
	description="The team space holds the company's month planning. Everyone sets their own hours, working days and time off in the Planner; this is the overview the planning's Capacity view compares with the estimates per month."
>
	{#snippet aside()}
		<div class="flex gap-2">
			<Button variant="outline" size="sm" href={resolve('/(protected)/planner')}>
				<CalendarClockIcon /> Edit in Planner
			</Button>
			<Button
				variant="outline"
				size="sm"
				href={resolve('/(protected)/spaces/[spaceId]/planning', { spaceId })}
			>
				<CalendarRangeIcon /> Open planning
			</Button>
			<Button
				variant="outline"
				size="sm"
				href={resolve('/(protected)/spaces/[spaceId]/lists/[listId]/settings', {
					spaceId,
					listId: planningGroupId
				})}
			>
				<Settings2Icon /> Statuses and fields
			</Button>
		</div>
	{/snippet}

	<div class="-mx-5 -my-4">
		<Table.Root class="text-[13px]">
			<Table.Header>
				<Table.Row class="text-[11.5px]">
					<Table.Head class="pl-5 text-ink3">Person</Table.Head>
					<Table.Head class="w-[220px] text-ink3">Per week</Table.Head>
					{#each months as month (month)}
						<Table.Head class="text-right text-ink3">
							{monthLabel(month, 'short')}
							<span class="block font-normal text-ink3">{workingDays(month)} days</span>
						</Table.Head>
					{/each}
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each rows as member (member.user_id)}
					<Table.Row>
						<Table.Cell class="pl-5">
							<span class="flex items-center gap-2">
								<UserAvatar userId={member.user_id} name={member.display_name} size="sm" />
								<span class="truncate text-ink">{member.display_name}</span>
							</span>
						</Table.Cell>
						<Table.Cell>
							<span class="flex items-center gap-3">
								<span class="w-10 text-right text-ink tnum">
									{formatHours(member.weekly_capacity_minutes)}
								</span>
								<span class="flex gap-0.5" aria-label="Working days">
									{#each WEEKDAYS as day, index (index)}
										<span
											class={member.work_days & (1 << index)
												? 'flex size-4 items-center justify-center rounded bg-lava/20 text-[9.5px] font-medium text-ink'
												: 'flex size-4 items-center justify-center rounded text-[9.5px] text-ink3/60'}
										>
											{day}
										</span>
									{/each}
								</span>
							</span>
						</Table.Cell>
						{#each months as month (month)}
							<Table.Cell class="text-right text-ink2 tnum">
								{formatHours(monthCapacity(member, month))}
							</Table.Cell>
						{/each}
					</Table.Row>
				{:else}
					<Table.Row>
						<Table.Cell colspan={2 + months.length} class="py-8 text-center text-ink3">
							Nobody is in the planning yet.
						</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
			<Table.Footer>
				<Table.Row>
					<Table.Cell class="pl-5 font-medium text-ink" colspan={2}>Team capacity</Table.Cell>
					{#each months as month (month)}
						<Table.Cell class="text-right font-medium text-ink tnum">
							{formatHours(teamCapacity(rows, month))}
						</Table.Cell>
					{/each}
				</Table.Row>
			</Table.Footer>
		</Table.Root>
	</div>
</SettingsCard>
