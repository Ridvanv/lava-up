<script lang="ts">
	import CalendarOffIcon from '@lucide/svelte/icons/calendar-off';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { PlannerMemberResponse, TimeOffKind, TimeOffResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { invalidate } from '$app/navigation';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Separator } from '#lib/components/ui/separator/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { countWorkDays, formatMinutes, TIME_OFF_LABEL, toggleDay, WEEKDAYS } from './workload';

	type Props = {
		open: boolean;
		member: PlannerMemberResponse | null;
		/** Time off loaded for the shown range (the sheet shows this person's). */
		timeOff: readonly TimeOffResponse[];
		isSelf: boolean;
		today: string;
	};
	let { open = $bindable(false), member, timeOff, isSelf, today }: Props = $props();

	const api = getAppProvider().api;
	const KINDS: readonly TimeOffKind[] = ['vacation', 'sick', 'holiday', 'other'];
	const PRESETS = [16, 24, 32, 36, 40] as const;

	let hours = $derived(member === null ? '40' : String(member.weekly_capacity_minutes / 60));
	let workDays = $derived(member?.work_days ?? 31);
	let saving = $state(false);
	let start = $derived(today);
	let end = $derived(today);
	let kind = $state<TimeOffKind>('vacation');
	let note = $state('');
	let adding = $state(false);

	const minutes = $derived(Math.round(Number(hours) * 60));
	const validHours = $derived(Number.isFinite(minutes) && minutes >= 0 && minutes <= 10_080);
	const mine = $derived(
		member === null ? [] : timeOff.filter((item) => item.user_id === member.user_id)
	);
	const perDay = $derived(countWorkDays(workDays) === 0 ? 0 : minutes / countWorkDays(workDays));
	const changed = $derived(
		member !== null && (minutes !== member.weekly_capacity_minutes || workDays !== member.work_days)
	);

	async function save(): Promise<void> {
		if (member === null || !validHours) return;
		saving = true;
		try {
			await api.planner.setCapacity(member.user_id, {
				weekly_capacity_minutes: minutes,
				work_days: workDays
			});
			toast.success('Availability saved');
			await invalidate('planner');
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not save the availability.'));
		} finally {
			saving = false;
		}
	}

	async function addTimeOff(): Promise<void> {
		if (member === null || start === '' || end === '') return;
		adding = true;
		try {
			await api.planner.createTimeOff({
				user_id: member.user_id,
				start_date: start,
				end_date: end < start ? start : end,
				kind,
				note: note.trim() === '' ? null : note.trim()
			});
			note = '';
			toast.success('Time off added');
			await invalidate('planner');
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not add the time off.'));
		} finally {
			adding = false;
		}
	}

	async function removeTimeOff(id: string): Promise<void> {
		try {
			await api.planner.deleteTimeOff(id);
			await invalidate('planner');
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not remove the time off.'));
		}
	}

	const range = (item: TimeOffResponse) =>
		item.start_date === item.end_date ? item.start_date : `${item.start_date} → ${item.end_date}`;
</script>

<Sheet.Root bind:open>
	<Sheet.Content class="w-full gap-0 overflow-y-auto sm:max-w-[440px]">
		{#if member !== null}
			<Sheet.Header class="border-b border-line px-6 py-5">
				<div class="flex items-center gap-3">
					<UserAvatar
						userId={member.user_id}
						name={member.display_name}
						size="default"
						class="size-10 text-[14px]"
					/>
					<div class="grid gap-0.5">
						<Sheet.Title>{isSelf ? 'My availability' : member.display_name}</Sheet.Title>
						<Sheet.Description>Capacity, working days and time off.</Sheet.Description>
					</div>
				</div>
			</Sheet.Header>

			<section class="grid gap-4 px-6 py-5" aria-labelledby="capacity-heading">
				<div class="flex items-baseline justify-between">
					<h3 id="capacity-heading" class="text-[13px] font-semibold text-ink">Capacity</h3>
					<span class="text-[12px] text-ink3">≈ {formatMinutes(perDay)} per working day</span>
				</div>
				<div class="grid gap-2">
					<Label for="planner-hours" class="text-[12px] text-ink2">Hours per week</Label>
					<div class="flex items-center gap-2">
						<Input
							id="planner-hours"
							type="number"
							min="0"
							max="168"
							step="0.5"
							bind:value={hours}
							aria-invalid={!validHours}
							class="w-24 tnum"
						/>
						<div class="flex flex-wrap gap-1">
							{#each PRESETS as preset (preset)}
								<Button
									size="sm"
									variant={minutes === preset * 60 ? 'secondary' : 'ghost'}
									class="h-7 px-2 text-[12px]"
									onclick={() => (hours = String(preset))}
								>
									{preset}h
								</Button>
							{/each}
						</div>
					</div>
				</div>
				<div class="grid gap-2">
					<span class="text-[12px] text-ink2">Working days</span>
					<div class="grid grid-cols-7 gap-1" role="group" aria-label="Working days">
						{#each WEEKDAYS as day, index (day)}
							{@const on = (workDays & (1 << index)) !== 0}
							<Button
								size="sm"
								variant="outline"
								aria-pressed={on}
								class={cn(
									'h-9 px-0 text-[12px] font-medium',
									on ? 'border-lava/60 bg-lava/15 text-ink hover:bg-lava/20' : 'text-ink3'
								)}
								onclick={() => (workDays = toggleDay(workDays, index))}
							>
								{day}
							</Button>
						{/each}
					</div>
				</div>
				<div class="flex justify-end">
					<Button disabled={!changed || !validHours || saving} onclick={() => void save()}>
						{saving ? 'Saving…' : 'Save capacity'}
					</Button>
				</div>
			</section>

			<Separator />

			<section class="grid gap-4 px-6 py-5" aria-labelledby="time-off-heading">
				<h3 id="time-off-heading" class="text-[13px] font-semibold text-ink">Time off</h3>
				<div class="grid grid-cols-2 gap-3">
					<div class="grid gap-1.5">
						<Label for="off-start" class="text-[12px] text-ink2">From</Label>
						<Input id="off-start" type="date" bind:value={start} />
					</div>
					<div class="grid gap-1.5">
						<Label for="off-end" class="text-[12px] text-ink2">To</Label>
						<Input id="off-end" type="date" min={start} bind:value={end} />
					</div>
					<div class="grid gap-1.5">
						<Label class="text-[12px] text-ink2">Type</Label>
						<Select.Root type="single" bind:value={kind}>
							<Select.Trigger class="w-full">{TIME_OFF_LABEL[kind]}</Select.Trigger>
							<Select.Content>
								{#each KINDS as option (option)}
									<Select.Item value={option}>{TIME_OFF_LABEL[option]}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div class="grid gap-1.5">
						<Label for="off-note" class="text-[12px] text-ink2">Note (optional)</Label>
						<Input id="off-note" maxlength={200} placeholder="e.g. Ski trip" bind:value={note} />
					</div>
				</div>
				<div class="flex justify-end">
					<Button
						variant="secondary"
						disabled={adding || start === ''}
						onclick={() => void addTimeOff()}
					>
						<CalendarOffIcon /> Add time off
					</Button>
				</div>

				{#if mine.length === 0}
					<p
						class="rounded-lg border border-dashed border-line px-3 py-4 text-center text-[12.5px] text-ink3"
					>
						No time off in the shown weeks.
					</p>
				{:else}
					<ul class="grid gap-1.5">
						{#each mine as item (item.id)}
							<li
								class="flex items-center gap-3 rounded-lg border border-line bg-card2/40 px-3 py-2"
							>
								<Badge variant="secondary" class="shrink-0">{TIME_OFF_LABEL[item.kind]}</Badge>
								<div class="grid min-w-0 flex-1">
									<span class="text-[12.5px] text-ink tnum">{range(item)}</span>
									{#if item.note !== null}
										<span class="truncate text-[12px] text-ink3">{item.note}</span>
									{/if}
								</div>
								<Button
									variant="ghost"
									size="icon-sm"
									aria-label="Remove time off"
									onclick={() => void removeTimeOff(item.id)}
								>
									<Trash2Icon />
								</Button>
							</li>
						{/each}
					</ul>
				{/if}
			</section>
		{/if}
	</Sheet.Content>
</Sheet.Root>
