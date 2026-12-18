<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { page } from '$app/state';
	import type { PageProps } from './$types';
	import SprintInsights from '#lib/features/sprints/components/SprintInsights.svelte';
	import StatusGroupTable from '#lib/features/sprints/components/StatusGroupTable.svelte';
	import { getSprintContext } from '#lib/features/sprints/sprint-context.js';
	import { groupByStatus } from '#lib/features/sprints/sprint-list.js';
	import BacklogSheet from '#lib/features/sprints/backlog/BacklogSheet.svelte';
	import BulkActionBar from '#lib/features/tasks/components/bulk/BulkActionBar.svelte';

	let { data }: PageProps = $props();
	const sprint = getSprintContext();
	const { tasks, view, today } = sprint;

	// Every status stays visible (also empty ones) so tasks can always be dropped into it.
	const groups = $derived(groupByStatus(sprint.statuses, tasks.tasks, true));
	let backlogOpen = $state(false);
	const spaceId = $derived(data.location?.space.id ?? null);

	const highlightKey = $derived(page.url.searchParams.get('task'));

	// `?add=task` (the sidebar's `+`): open the new-task row in the first status.
	$effect(() => {
		if (page.url.searchParams.get('add') !== 'task') return;

		const firstStatusId = untrack(() => groups[0]?.status.id ?? null);

		untrack(() => (view.addingIn = firstStatusId));
	});

	// A task opened from search: scroll its row into view.
	$effect(() => {
		const key = highlightKey;

		if (key === null) return;
		void tick().then(() =>
			document.getElementById(`task-${key}`)?.scrollIntoView({ block: 'center' })
		);
	});
</script>

<svelte:head><title>{sprint.sprint.name} · List — Lava Up</title></svelte:head>

<SprintInsights
	onOpenBacklog={() => (backlogOpen = true)}
	{view}
	total={tasks.tasks.length}
	unassigned={tasks.tasks.filter((task) => task.assignees.length === 0).length}
	unestimated={tasks.tasks.filter((task) => task.story_points === null).length}
/>
<div class="px-6 pb-10">
	{#each groups as group (group.status.id)}
		<StatusGroupTable
			{group}
			{view}
			{tasks}
			{today}
			{highlightKey}
			statuses={[...sprint.statuses]}
		/>
	{:else}
		<p class="mt-10 text-center text-[13px] text-ink3">This sprint has no tasks yet.</p>
	{/each}
</div>

<BacklogSheet bind:open={backlogOpen} sprint={sprint.sprint} sprintTasks={tasks} {spaceId} />

<BulkActionBar
	tasks={tasks.tasks.filter((task) => view.selected.includes(task.id))}
	statusesFor={() => sprint.statuses}
	onClear={() => (view.selected = [])}
/>
