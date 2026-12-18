<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import FlagIcon from '@lucide/svelte/icons/flag';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { StatusResponse, TaskPriority, TaskResponse } from '@lavaup/sdk/rest';
	import { PRIORITY_LABELS, PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { runBulk } from '../../bulk-run';
	import { sprintPointSelection, type SprintPointSelection } from '../../sprint-points.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import BulkMoveMenu from '../BulkMoveMenu.svelte';
	import SelectionBar from '../SelectionBar.svelte';
	import SprintPointOptions from '../SprintPointOptions.svelte';
	import BulkPeopleTags from './BulkPeopleTags.svelte';

	// The floating bulk-action bar of sprint-view-ticket-selected.png, shared by sprint views and backlog.
	type Props = {
		tasks: readonly TaskResponse[];
		/** A list's statuses; tasks of several lists are matched by status name. */
		statusesFor: (groupId: string) => readonly StatusResponse[];
		onClear: () => void;
	};
	let { tasks, statusesFor, onClear }: Props = $props();

	const actions = getTaskActions();
	const user = getUserProvider();
	const canDelete = $derived(user.can('tasks.delete'));
	let confirming = $state(false);

	const commonPoints = $derived.by((): SprintPointSelection | undefined => {
		const first = tasks[0];

		if (first === undefined) return undefined;
		const selected = sprintPointSelection(first.story_points);

		return tasks.every((task) => sprintPointSelection(task.story_points) === selected)
			? selected
			: undefined;
	});
	const statusNames = $derived([
		...new Map(
			tasks.flatMap((task) => statusesFor(task.group_id)).map((status) => [status.name, status])
		).values()
	]);
	const PRIORITIES: readonly (TaskPriority | null)[] = ['urgent', 'high', 'normal', 'low', null];
	const item =
		'flex h-7 items-center gap-1.5 rounded-md px-2 text-[12.5px] text-ink hover:bg-hover data-[state=open]:bg-hover';

	function setStatus(name: string): void {
		void runBulk(
			tasks,
			async (task) => {
				const status = statusesFor(task.group_id).find((candidate) => candidate.name === name);

				if (status === undefined) throw new Error(`No status "${name}" in this list`);
				await actions.setStatus(task, status);
			},
			`moved to ${name}`
		);
	}

	function savePoints(value: SprintPointSelection): void {
		void runBulk(
			tasks,
			(task) => actions.setPoints(task, value),
			value === null ? 'cleared' : `set to ${String(value)} pts`
		);
	}

	async function destroy(): Promise<void> {
		confirming = false;
		await runBulk(tasks, (task) => actions.remove(task), 'deleted');
		onClear();
	}

	async function archive(): Promise<void> {
		await runBulk(tasks, (task) => actions.archive(task), 'archived');
		onClear();
	}
</script>

<SelectionBar count={tasks.length} {onClear}>
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class={item}>Status</DropdownMenu.Trigger>
		<DropdownMenu.Content side="top" class="w-48">
			{#each statusNames as status (status.name)}
				<DropdownMenu.Item onSelect={() => setStatus(status.name)}>
					<StatusIcon category={status.category} color={status.color} />{status.name}
				</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<BulkPeopleTags {tasks} />
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class={`${item} w-7 justify-center px-0`} aria-label="Priority">
			<FlagIcon class="size-4 text-ink2" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content side="top" class="w-44">
			{#each PRIORITIES as priority (priority ?? 'none')}
				<DropdownMenu.Item
					onSelect={() =>
						void runBulk(
							tasks,
							(task) => actions.setPriority(task, priority),
							priority === null ? 'priority cleared' : `set to ${PRIORITY_LABELS[priority]}`
						)}
				>
					<PriorityIcon {priority} showLabel={false} />{priority === null
						? 'No priority'
						: PRIORITY_LABELS[priority]}
				</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class={item} aria-label="Sprint points">
			<HexagonIcon class="size-3.5 text-ink2" /> –
		</DropdownMenu.Trigger>
		<DropdownMenu.Content side="top" class="w-44">
			<SprintPointOptions selected={commonPoints} onSelect={savePoints} />
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<BulkMoveMenu {tasks} onDone={onClear} />
	{#if canDelete}
		<Button
			variant="ghost"
			class={`h-auto justify-start font-normal ${item} text-bad hover:bg-bad/10`}
			onclick={() => (confirming = true)}
		>
			<Trash2Icon class="size-3.5" /> Delete
		</Button>
	{:else}
		<Button variant="ghost" class={item} onclick={() => void archive()}>
			<ArchiveIcon class="size-3.5" /> Archive
		</Button>
	{/if}
</SelectionBar>

<Dialog.Root bind:open={confirming}>
	<Dialog.Content class="border-line sm:max-w-[420px]">
		<Dialog.Header>
			<Dialog.Title>Delete {tasks.length} task{tasks.length === 1 ? '' : 's'}?</Dialog.Title>
			<Dialog.Description>
				This permanently deletes them with their comments and attachments. Archive instead if you
				may need them later.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="ghost" onclick={() => (confirming = false)}>Cancel</Button>
			<Button
				variant="outline"
				onclick={() => {
					confirming = false;
					void archive();
				}}
			>
				Archive
			</Button>
			<Button class="bg-bad text-white hover:bg-bad/85" onclick={() => void destroy()}>
				Delete
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
