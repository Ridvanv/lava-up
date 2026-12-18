<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import UndoIcon from '@lucide/svelte/icons/undo-2';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// Bulk Action Toolbar → Move/Add (ClickUp). Each task goes to its own list's sprint.
	type Props = { tasks: readonly TaskResponse[]; onDone: () => void };
	let { tasks, onDone }: Props = $props();

	const shell = getShellState();
	const actions = getTaskActions();
	const lists = $derived([...new Set(tasks.map((task) => task.group_id))]);
	const single = $derived(lists.length === 1 ? (lists[0] ?? null) : null);
	const sprints = $derived(
		single === null ? [] : shell.sprintsOf(single).filter((sprint) => sprint.status !== 'completed')
	);
	// Tasks whose list has a current sprint they are not already in.
	const withCurrent = $derived(
		tasks.filter((task) => {
			const current = shell.currentSprintOf(task.group_id);

			return current !== null && current.id !== task.sprint_id;
		})
	);
	const inSprint = $derived(tasks.filter((task) => task.sprint_id !== null));
	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;

	async function run(work: () => Promise<unknown>, done: string): Promise<void> {
		try {
			await work();
			toast.success(done);
			onDone();
		} catch (error) {
			toast.error(describeApiError(error, 'Some tasks could not be moved.'));
		}
	}

	const toCurrent = () =>
		run(
			async () => {
				const byList = Map.groupBy(withCurrent, (task) => task.group_id);

				for (const [groupId, items] of byList) {
					const current = shell.currentSprintOf(groupId);

					if (current !== null)
						await actions.planInto(
							current.id,
							items.map((task) => task.id)
						);
				}
			},
			`${String(withCurrent.length)} moved to the current sprint`
		);
	const toSprint = (sprintId: string, name: string) =>
		run(
			() =>
				actions.planInto(
					sprintId,
					tasks.map((task) => task.id)
				),
			`${String(tasks.length)} moved to ${name}`
		);
	const toBacklog = () =>
		run(() => actions.returnToBacklog(inSprint), `${String(inSprint.length)} moved to the backlog`);
</script>

<DropdownMenu.Root>
	<!-- The design's "Move to…" select (ClickUp's Move/Add): current sprint, a sprint, or the backlog. -->
	<DropdownMenu.Trigger
		class="flex h-7 w-40 items-center justify-between gap-1.5 rounded-md border border-line bg-app px-2.5 text-[12.5px] text-ink hover:border-ink3/60 data-[state=open]:border-lava"
	>
		Move to… <ChevronDownIcon class="size-3.5 text-ink3" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content side="top" align="center" class="w-60">
		<DropdownMenu.Item disabled={withCurrent.length === 0} onSelect={() => void toCurrent()}>
			<ArrowRightIcon /> Move to current sprint
			{#if withCurrent.length < tasks.length && withCurrent.length > 0}<DropdownMenu.Shortcut>
					{withCurrent.length}
				</DropdownMenu.Shortcut>{/if}
		</DropdownMenu.Item>
		<DropdownMenu.Sub>
			<DropdownMenu.SubTrigger disabled={sprints.length === 0}>
				<StatusIcon category="active" /> Move to sprint
			</DropdownMenu.SubTrigger>
			<DropdownMenu.SubContent class="w-52">
				{#each sprints as sprint (sprint.id)}
					<DropdownMenu.Item onSelect={() => void toSprint(sprint.id, sprint.name)}>
						<StatusIcon category={CATEGORY[sprint.status]} />{sprint.name}
					</DropdownMenu.Item>
				{/each}
			</DropdownMenu.SubContent>
		</DropdownMenu.Sub>
		<DropdownMenu.Item disabled={inSprint.length === 0} onSelect={() => void toBacklog()}>
			<UndoIcon /> Move to backlog
		</DropdownMenu.Item>
		{#if single === null}
			<DropdownMenu.Separator />
			<DropdownMenu.Label class="text-[11.5px] font-normal text-ink3">
				Pick tasks of one list to choose a specific sprint.
			</DropdownMenu.Label>
		{/if}
	</DropdownMenu.Content>
</DropdownMenu.Root>
