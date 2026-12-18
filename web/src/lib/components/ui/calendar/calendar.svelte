<script lang="ts">
	import type { DateValue } from '@internationalized/date';
	import { Calendar as CalendarPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';
	import CalendarCell from './calendar-cell.svelte';
	import CalendarDay from './calendar-day.svelte';
	import CalendarGridBody from './calendar-grid-body.svelte';
	import CalendarGridHead from './calendar-grid-head.svelte';
	import CalendarGridRow from './calendar-grid-row.svelte';
	import CalendarGrid from './calendar-grid.svelte';
	import CalendarHeadCell from './calendar-head-cell.svelte';
	import CalendarHeader from './calendar-header.svelte';
	import CalendarHeading from './calendar-heading.svelte';
	import CalendarMonth from './calendar-month.svelte';
	import CalendarMonths from './calendar-months.svelte';
	import CalendarNav from './calendar-nav.svelte';
	import CalendarNextButton from './calendar-next-button.svelte';
	import CalendarPrevButton from './calendar-prev-button.svelte';

	// Lava Up: a single-date calendar only (the due-date picker). Typed props instead of the
	// generated multi-mode version, which needed a cast and `any` for its union value.
	type Props = {
		value: DateValue | undefined;
		onValueChange: (value: DateValue | undefined) => void;
		class?: string;
		locale?: string;
	};

	let { value, onValueChange, class: className, locale = 'en-US' }: Props = $props();
</script>

<CalendarPrimitive.Root
	type="single"
	{value}
	{onValueChange}
	weekdayFormat="short"
	{locale}
	class={cn(
		'group/calendar bg-background p-2 [--cell-radius:var(--radius-md)] [--cell-size:--spacing(7)] in-data-[slot=popover-content]:bg-transparent',
		className
	)}
>
	{#snippet children({ months, weekdays })}
		<CalendarMonths>
			<CalendarNav>
				<CalendarPrevButton />
				<CalendarNextButton />
			</CalendarNav>
			{#each months as month (month)}
				<CalendarMonth>
					<CalendarHeader><CalendarHeading /></CalendarHeader>
					<CalendarGrid>
						<CalendarGridHead>
							<CalendarGridRow class="select-none">
								{#each weekdays as weekday, weekdayIndex (weekdayIndex)}
									<CalendarHeadCell>{weekday.slice(0, 2)}</CalendarHeadCell>
								{/each}
							</CalendarGridRow>
						</CalendarGridHead>
						<CalendarGridBody>
							{#each month.weeks as weekDates (weekDates)}
								<CalendarGridRow class="mt-2 w-full">
									{#each weekDates as date (date)}
										<CalendarCell {date} month={month.value}><CalendarDay /></CalendarCell>
									{/each}
								</CalendarGridRow>
							{/each}
						</CalendarGridBody>
					</CalendarGrid>
				</CalendarMonth>
			{/each}
		</CalendarMonths>
	{/snippet}
</CalendarPrimitive.Root>
