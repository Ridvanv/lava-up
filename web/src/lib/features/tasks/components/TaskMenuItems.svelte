<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import UndoIcon from '@lucide/svelte/icons/undo-2';
	import { toast } from 'svelte-sonner';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { copyText } from '#lib/clipboard.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import * as ContextMenu from '#lib/components/ui/context-menu/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// One item set for the row's ⋯ menu and its right-click menu (ClickUp: "Move To → Current Sprint").
	type Props = {
		kind: 'dropdown' | 'context';
		task: TaskResponse;
		statuses?: readonly StatusResponse[];
		onRename: () => void;
	};
	let { kind, task, statuses = [], onRename }: Props = $props();

	const Menu = $derived(kind === 'context' ? ContextMenu : DropdownMenu);
	const shell = getShellState();
	const actions = getTaskActions();
	const current = $derived(shell.currentSprintOf(task.group_id));
	const sprints = $derived(
		shell
			.sprintsOf(task.group_id)
			.filter((sprint) => sprint.status !== 'completed' && sprint.id !== task.sprint_id)
	);
	const CATEGORY = { planned: 'not_started', active: 'active', completed: 'completed' } as const;

	const fail = (message: string) => (error: unknown) =>
		toast.error(describeApiError(error, message));
	const plan = (sprintId: string, name: string) =>
		actions
			.planInto(sprintId, [task.id])
			.then(() => toast.success(`${task.key} → ${name}`), fail('Could not change the sprint.'));
	const toBacklog = () =>
		actions
			.returnToBacklog([task])
			.then(() => toast.success(`${task.key} moved to the backlog`), fail('Could not move it.'));
	const setStatus = (status: StatusResponse) =>
		actions.setStatus(task, status).catch(fail('Could not change the status.'));
	const copyKey = () =>
		copyText(task.key).then(
			() => toast.success(`${task.key} copied`),
			() => toast.error('Could not copy the key')
		);
	const archive = () =>
		actions
			.archive(task)
			.then(() => toast.success(`${task.key} archived`), fail('Could not archive the task.'));
</script>

<Menu.Label class="font-mono text-[11px] text-ink3">{task.key}</Menu.Label>
{#if current !== null && current.id !== task.sprint_id}
	<Menu.Item onSelect={() => void plan(current.id, current.name)}>
		<ArrowRightIcon /> Move to current sprint
	</Menu.Item>
{/if}
<Menu.Sub>
	<!-- Always opens, even with no other sprint to pick, so the option never looks broken. -->
	<Menu.SubTrigger>
		<StatusIcon category="active" /> Move to sprint
	</Menu.SubTrigger>
	<Menu.SubContent class="w-52">
		{#each sprints as sprint (sprint.id)}
			<Menu.Item onSelect={() => void plan(sprint.id, sprint.name)}>
				<StatusIcon category={CATEGORY[sprint.status]} />{sprint.name}
				<Menu.Shortcut>{sprint.status === 'active' ? 'Current' : 'Planned'}</Menu.Shortcut>
			</Menu.Item>
		{:else}
			<Menu.Item disabled>No other planned or active sprint</Menu.Item>
		{/each}
	</Menu.SubContent>
</Menu.Sub>
{#if task.sprint_id !== null}
	<Menu.Item onSelect={() => void toBacklog()}><UndoIcon /> Move to backlog</Menu.Item>
{/if}
{#if statuses.length > 0}
	<Menu.Sub>
		<Menu.SubTrigger>
			<StatusIcon category={task.status.category} color={task.status.color} /> Move to status
		</Menu.SubTrigger>
		<Menu.SubContent class="w-48">
			{#each statuses as status (status.id)}
				<Menu.Item disabled={status.id === task.status.id} onSelect={() => void setStatus(status)}>
					<StatusIcon category={status.category} color={status.color} />{status.name}
				</Menu.Item>
			{/each}
		</Menu.SubContent>
	</Menu.Sub>
{/if}
<Menu.Separator />
<Menu.Item onSelect={onRename}><PencilIcon /> Rename</Menu.Item>
<Menu.Item onSelect={() => void copyKey()}><CopyIcon /> Copy key</Menu.Item>
<Menu.Separator />
<Menu.Item onSelect={() => void archive()}><ArchiveIcon /> Archive</Menu.Item>
