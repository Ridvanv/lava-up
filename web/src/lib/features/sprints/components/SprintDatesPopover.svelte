<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { SprintResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { describeApiError } from '../describe-error';
	import { formatRange } from '../sprint-list';

	// The header's date range: managers change the sprint's start and end here (completed sprints are fixed).
	type Props = { sprint: SprintResponse; class?: string };
	let { sprint, class: className }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const editable = $derived(user.can('sprints.manage') && sprint.status !== 'completed');

	let open = $state(false);
	let start = $state('');
	let end = $state('');
	let saving = $state(false);
	const valid = $derived(start !== '' && end !== '' && start <= end);

	async function save(): Promise<void> {
		saving = true;
		try {
			await app.api.sprints.update(sprint.id, { start_date: start, end_date: end });
			toast.success('Sprint dates updated');
			open = false;
			await refreshAll();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not change the dates.'));
		} finally {
			saving = false;
		}
	}
</script>

{#if editable}
	<Popover.Root
		bind:open
		onOpenChange={(next: boolean) => {
			if (next) {
				start = sprint.start_date;
				end = sprint.end_date;
			}
		}}
	>
		<Popover.Trigger class={className} aria-label="Change the sprint dates">
			<CalendarIcon class="size-3.5" />{formatRange(sprint.start_date, sprint.end_date)}
		</Popover.Trigger>
		<Popover.Content align="start" class="grid w-72 gap-3 p-4">
			<h3 class="text-[13px] font-semibold text-ink">Sprint dates</h3>
			<form
				class="grid gap-3"
				onsubmit={(event) => {
					event.preventDefault();
					if (valid) void save();
				}}
			>
				<div class="grid grid-cols-2 gap-2">
					<label class="grid gap-1 text-[12px] text-ink3">
						Start
						<Input type="date" bind:value={start} class="h-8 text-[13px]" required />
					</label>
					<label class="grid gap-1 text-[12px] text-ink3">
						End
						<Input type="date" bind:value={end} min={start} class="h-8 text-[13px]" required />
					</label>
				</div>
				{#if start !== '' && end !== '' && start > end}
					<p class="text-[12px] text-bad">The end can't be before the start.</p>
				{/if}
				<div class="flex justify-end gap-1.5">
					<Button type="button" variant="ghost" size="sm" onclick={() => (open = false)}>
						Cancel
					</Button>
					<Button type="submit" size="sm" disabled={!valid || saving}>Save</Button>
				</div>
			</form>
		</Popover.Content>
	</Popover.Root>
{:else}
	<span class={className}>
		<CalendarIcon class="size-3.5" />{formatRange(sprint.start_date, sprint.end_date)}
	</span>
{/if}
