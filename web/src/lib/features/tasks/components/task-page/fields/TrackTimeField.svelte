<script lang="ts">
	import PlayIcon from '@lucide/svelte/icons/play';
	import SquareIcon from '@lucide/svelte/icons/square';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { getTaskPage } from '../../../task-page-state.svelte';
	import { formatClock, formatMinutes } from '../../../time-format';
	import { FIELD_TRIGGER } from './field-classes';
	import TimeEntries from './TimeEntries.svelte';

	// Track time (ClickUp): ▶ Start runs a timer for the signed-in user on this task, ■ stops it.
	// Tracked time (task and subtasks) shows next to it; the list button opens the entries and "Add time".
	const page = getTaskPage();
	const user = getUserProvider();
	let now = $state(Date.now());
	let busy = $state(false);

	const running = $derived(page.runningEntry(user.me?.id));
	const spent = $derived(page.time?.spent_seconds ?? 0);
	const elapsed = $derived(
		running === undefined
			? 0
			: Math.max(0, Math.floor((now - new Date(running.started_at).getTime()) / 1000))
	);

	$effect(() => {
		if (running === undefined) return;
		const tick = setInterval(() => (now = Date.now()), 1000);

		return () => clearInterval(tick);
	});

	async function toggle(): Promise<void> {
		busy = true;
		try {
			if (running === undefined) await page.startTimer();
			else await page.stopTimer(running);
			now = Date.now();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not change the timer.'));
		} finally {
			busy = false;
		}
	}
</script>

<div class="flex items-center gap-2">
	<Button
		variant="ghost"
		class={FIELD_TRIGGER}
		aria-label={running === undefined ? 'Start timer' : 'Stop timer'}
		disabled={busy}
		onclick={() => void toggle()}
	>
		{#if running === undefined}
			<PlayIcon class="size-3.5 fill-current text-ink3" />
			<span class="text-ink3">Start</span>
		{:else}
			<SquareIcon class="size-3 fill-bad text-bad" />
			<span class="text-ink tnum">{formatClock(elapsed)}</span>
		{/if}
	</Button>
	{#if spent >= 60}
		<span class="text-[12px] text-ink3 tnum">{formatMinutes(Math.floor(spent / 60))} tracked</span>
	{/if}
	<TimeEntries taskId={page.task.id} />
</div>
