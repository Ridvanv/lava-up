<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { dueTone } from '#lib/features/sprints/sprint-list.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import DateField from './DateField.svelte';

	// ClickUp's "Dates" property: Start → Due, each its own calendar.
	type Props = { task: TaskResponse; today: string; disabled?: boolean };
	let { task, today, disabled = false }: Props = $props();

	const actions = getTaskActions();
	const tone = $derived.by(() => {
		const state = dueTone(task.due_date, today, task.status.category === 'completed');

		if (state === 'overdue') return 'text-bad';

		return state === 'today' ? 'text-warn' : undefined;
	});

	const run = (work: Promise<void>, failure: string) =>
		void work.catch((error: unknown) => toast.error(describeApiError(error, failure)));
</script>

<div class="flex min-w-0 items-center">
	<DateField
		value={task.start_date}
		label="Start"
		{today}
		{disabled}
		onSave={(next: string | null) =>
			run(actions.setStartDate(task, next), 'Could not change the start date.')}
	/>
	<ArrowRightIcon class="size-3.5 shrink-0 text-ink3" />
	<DateField
		value={task.due_date}
		label="Due"
		{today}
		{tone}
		{disabled}
		onSave={(next: string | null) =>
			run(actions.setDueDate(task, next), 'Could not change the due date.')}
	/>
</div>
