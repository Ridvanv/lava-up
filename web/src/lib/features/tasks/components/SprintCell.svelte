<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// ClickUp's Sprints column: "Add to Sprint" when the task has none; otherwise the sprint chip,
	// which opens the picker to move it, with × (on hover) to send it back to the backlog.
	let { task }: { task: TaskResponse } = $props();

	const shell = getShellState();
	const actions = getTaskActions();
	const sprints = $derived(shell.sprintsOf(task.group_id));
	const current = $derived(sprints.find((sprint) => sprint.id === task.sprint_id) ?? null);
	const choices = $derived(
		sprints.filter((sprint) => sprint.status !== 'completed' && sprint.id !== task.sprint_id)
	);
	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;

	function plan(sprintId: string): void {
		const name = sprints.find((sprint) => sprint.id === sprintId)?.name ?? 'the sprint';

		actions.planInto(sprintId, [task.id]).then(
			() => toast.success(`${task.key} → ${name}`),
			(error: unknown) => toast.error(describeApiError(error, 'Could not change the sprint.'))
		);
	}

	function remove(): void {
		actions.returnToBacklog([task]).then(
			() => toast.success(`${task.key} moved to the backlog`),
			(error: unknown) =>
				toast.error(describeApiError(error, 'Could not remove it from the sprint.'))
		);
	}
</script>

<div class="group/sprint flex min-w-0 items-center gap-1">
	<DropdownMenu.Root>
		{#if current === null}
			<DropdownMenu.Trigger
				class="flex h-6 items-center gap-1 rounded-md border border-dashed border-line px-1.5 text-[12px] text-ink3 hover:border-lava/60 hover:text-ink"
				aria-label={`Add ${task.key} to a sprint`}
			>
				<PlusIcon class="size-3" /> Add to Sprint
			</DropdownMenu.Trigger>
		{:else}
			<DropdownMenu.Trigger
				class="flex h-6 min-w-0 items-center gap-1 rounded-md bg-hover px-1.5 text-[12px] text-ink hover:bg-hover/70"
				aria-label={`${task.key} is in ${current.name}; change sprint`}
			>
				<StatusIcon category={CATEGORY[current.status]} class="size-3" />
				<span class="truncate">{current.name}</span>
			</DropdownMenu.Trigger>
		{/if}
		<DropdownMenu.Content align="start" class="w-56">
			<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				{current === null ? 'Add to sprint' : 'Move to sprint'}
			</DropdownMenu.Label>
			{#each choices as sprint (sprint.id)}
				<DropdownMenu.Item onSelect={() => plan(sprint.id)}>
					<StatusIcon category={CATEGORY[sprint.status]} />{sprint.name}
					<DropdownMenu.Shortcut>
						{sprint.status === 'active' ? 'Current' : 'Planned'}
					</DropdownMenu.Shortcut>
				</DropdownMenu.Item>
			{:else}
				<DropdownMenu.Item disabled>No planned or active sprint</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	{#if current !== null}
		<Button
			variant="ghost"
			class="flex size-5 shrink-0 items-center justify-center rounded font-normal text-ink3 opacity-0 group-hover/sprint:opacity-100 hover:bg-hover hover:text-bad focus-visible:opacity-100"
			aria-label={`Remove ${task.key} from ${current.name}`}
			onclick={remove}
		>
			<XIcon class="size-3" />
		</Button>
	{/if}
</div>
