<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { saveThenRefresh } from '../save-then-refresh';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// The task's sprint (ClickUp's Sprints field): pick a planned or active sprint of the list, or send the
	// task back to the backlog. Only top-level tasks are planned; subtasks follow their parent.
	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const app = getAppProvider();
	const shell = getShellState();
	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;
	const sprints = $derived(shell.sprintsOf(task.group_id));
	const current = $derived(sprints.find((sprint) => sprint.id === task.sprint_id) ?? null);
	const choices = $derived(sprints.filter((sprint) => sprint.status !== 'completed'));

	function plan(sprintId: string | null): void {
		if (sprintId === task.sprint_id) return;
		void saveThenRefresh(
			() =>
				sprintId === null
					? app.api.sprints.returnToBacklog(task.group_id, { task_ids: [task.id] })
					: app.api.sprints.addTasks(sprintId, { task_ids: [task.id] }),
			'Could not change the sprint.'
		);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={FIELD_TRIGGER} aria-label="Sprint" {disabled}>
		{#if current === null}
			<span class={FIELD_EMPTY}>Backlog</span>
		{:else}
			<StatusIcon category={CATEGORY[current.status]} class="size-3.5" />
			<span class="truncate">{current.name}</span>
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-60">
		{#each choices as sprint (sprint.id)}
			<DropdownMenu.Item onSelect={() => plan(sprint.id)}>
				<StatusIcon category={CATEGORY[sprint.status]} />
				<span class="truncate">{sprint.name}</span>
				{#if sprint.id === task.sprint_id}
					<CheckIcon class="ml-auto size-3.5 text-lava2" />
				{:else}
					<DropdownMenu.Shortcut>
						{sprint.status === 'active' ? 'Current' : 'Planned'}
					</DropdownMenu.Shortcut>
				{/if}
			</DropdownMenu.Item>
		{:else}
			<DropdownMenu.Item disabled>No planned or active sprint</DropdownMenu.Item>
		{/each}
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => plan(null)} disabled={task.sprint_id === null}>
			Move to backlog
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
