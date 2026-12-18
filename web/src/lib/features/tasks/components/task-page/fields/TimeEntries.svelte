<script lang="ts">
	import ListIcon from '@lucide/svelte/icons/list';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { formatDay, todayIso } from '#lib/features/sprints/sprint-list.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { getTaskPage } from '../../../task-page-state.svelte';
	import { formatMinutes, parseEstimate } from '../../../time-format';
	import { saveThenRefresh } from '../save-then-refresh';

	// The task's time entries (ClickUp's time tracking popover): who tracked how long and when, with
	// "Add time" for work done without the timer ("1h 30m" on a day, with a note). You can delete your own.
	type Props = { taskId: string; disabled?: boolean };
	let { taskId, disabled = false }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const page = getTaskPage();
	let duration = $state('');
	let day = $state(todayIso());
	let note = $state('');
	let saving = $state(false);
	const minutes = $derived(parseEstimate(duration));
	const entries = $derived(page.entries.filter((entry) => entry.ended_at !== null));

	/** Today's entry ends now; an earlier day's starts at 9:00 that day. */
	function startOf(length: number): string {
		if (day === todayIso()) return new Date(Date.now() - length * 1000).toISOString();

		return new Date(`${day}T09:00:00`).toISOString();
	}

	async function add(): Promise<void> {
		if (minutes === null || minutes <= 0 || saving) return;
		const seconds = minutes * 60;
		const text = note.trim();

		saving = true;
		const saved = await saveThenRefresh(
			() =>
				app.api.time.createManual(taskId, {
					duration_seconds: seconds,
					started_at: startOf(seconds),
					note: text === '' ? null : text
				}),
			'Could not add the time.'
		);

		saving = false;
		if (saved) {
			duration = '';
			note = '';
		}
	}

	const remove = (id: string) =>
		void saveThenRefresh(() => app.api.time.delete(id), 'Could not delete the entry.');
</script>

<Popover.Root>
	<Popover.Trigger
		class="flex size-7 items-center justify-center rounded-md text-ink3 hover:bg-hover hover:text-ink data-[state=open]:bg-hover"
		aria-label="Time entries"
	>
		<ListIcon class="size-3.5" />
	</Popover.Trigger>
	<Popover.Content align="start" class="grid w-96 gap-2 p-0">
		<div class="max-h-64 overflow-y-auto p-1.5">
			{#each entries as entry (entry.id)}
				<div class="group/entry flex items-center gap-2 rounded-md px-2 py-1.5 hover:bg-hover/60">
					<div class="min-w-0 flex-1">
						<p class="truncate text-[13px] text-ink">
							{entry.user_name}
							<span class="text-ink3">· {formatDay(todayIso(new Date(entry.started_at)))}</span>
						</p>
						{#if entry.note !== null}
							<p class="truncate text-[12px] text-ink3">{entry.note}</p>
						{/if}
					</div>
					<span class="text-[13px] text-ink2 tnum">
						{formatMinutes(Math.round((entry.duration_seconds ?? 0) / 60))}
					</span>
					{#if entry.user_id === user.me?.id}
						<Button
							variant="ghost"
							size="icon"
							class="size-6 text-ink3 opacity-0 group-hover/entry:opacity-100 hover:text-bad focus-visible:opacity-100"
							aria-label="Delete time entry"
							onclick={() => remove(entry.id)}
						>
							<Trash2Icon class="size-3.5" />
						</Button>
					{/if}
				</div>
			{:else}
				<p class="px-2 py-3 text-[12px] text-ink3">No time tracked yet.</p>
			{/each}
		</div>
		{#if !disabled}
			<form
				class="grid gap-2 border-t border-line2 p-2.5"
				onsubmit={(event) => {
					event.preventDefault();
					void add();
				}}
			>
				<div class="flex gap-2">
					<Input
						bind:value={duration}
						placeholder="e.g. 1h 30m"
						aria-label="Time spent"
						class="h-8 flex-1 text-[13px]"
					/>
					<Input
						type="date"
						bind:value={day}
						max={todayIso()}
						aria-label="Day"
						class="h-8 w-36 text-[13px]"
					/>
				</div>
				<Input
					bind:value={note}
					maxlength={500}
					placeholder="Note (optional)"
					aria-label="Note"
					class="h-8 text-[13px]"
				/>
				<Button type="submit" size="sm" disabled={minutes === null || minutes <= 0 || saving}>
					Add time
				</Button>
			</form>
		{/if}
	</Popover.Content>
</Popover.Root>
