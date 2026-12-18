<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import CornerLeftUpIcon from '@lucide/svelte/icons/corner-left-up';
	import { refreshAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { todayIso } from '#lib/features/sprints/sprint-list.js';
	import InlineText from '#lib/features/tasks/components/task-page/InlineText.svelte';
	import DescriptionEditor from '#lib/features/tasks/components/task-page/DescriptionEditor.svelte';
	import TaskAttachments from '#lib/features/tasks/components/task-page/attachments/TaskAttachments.svelte';
	import TaskChecklists from '#lib/features/tasks/components/task-page/checklists/TaskChecklists.svelte';
	import TaskFields from '#lib/features/tasks/components/task-page/custom-fields/TaskFields.svelte';
	import TaskRelations from '#lib/features/tasks/components/task-page/relations/TaskRelations.svelte';
	import TaskFeed from '#lib/features/tasks/components/task-page/TaskFeed.svelte';
	import TaskPageHeader from '#lib/features/tasks/components/task-page/TaskPageHeader.svelte';
	import TaskKindMenu from '#lib/features/tasks/components/task-page/TaskKindMenu.svelte';
	import { saveThenRefresh } from '#lib/features/tasks/components/task-page/save-then-refresh.js';
	import TaskGitHub from '#lib/features/tasks/components/task-page/TaskGitHub.svelte';
	import TaskProperties from '#lib/features/tasks/components/task-page/TaskProperties.svelte';
	import TaskSubtasks from '#lib/features/tasks/components/task-page/TaskSubtasks.svelte';
	import { setTaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { followAutomations, watchTask } from '#lib/features/tasks/task-live.js';
	import { setTaskPage, TaskPageState } from '#lib/features/tasks/task-page-state.svelte.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import type { PageProps } from './$types';

	// A task as a full window (ClickUp's task view): the main column edits the task in place, the right panel
	// holds comments and history. Edits go through TaskActions, like the list views; after each save the
	// page reloads so the history shows it.
	let { data }: PageProps = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const state = new TaskPageState(
		app,
		untrack(() => data)
	);
	const today = todayIso();
	const canEdit = $derived(user.can('tasks.manage') || user.can('tasks.update_assigned'));
	const task = $derived(state.task);

	setTaskPage(state);
	setTaskActions(state.actions);
	state.actions.onSaved = () => {
		void refreshAll();
		void followAutomations(app, task.id);
	};
	$effect(() => {
		state.sync(data);
	});
	// Automation comments and others' edits show up without a reload.
	$effect(() => watchTask(app, task.id));

	async function change(body: { title?: string; description?: string | null }, failure: string) {
		try {
			await app.api.tasks.update(task.id, body);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, failure));
		}
	}
</script>

<svelte:head>
	<title>{task.key} · {task.title} — Lava Up</title>
</svelte:head>

<div class="grid h-full grid-rows-[auto_minmax(0,1fr)]">
	<TaskPageHeader
		{task}
		statuses={data.statuses}
		location={data.location}
		backlogHref={data.backlogHref}
	/>

	<div class="grid min-h-0 xl:grid-cols-[minmax(0,1fr)_420px]">
		<div class="min-h-0 overflow-y-auto">
			<div class="mx-auto grid max-w-[920px] gap-6 px-10 py-7">
				{#if task.archived_at !== null}
					<div
						class="flex items-center gap-2 rounded-lg border border-warn/40 bg-warn/10 px-3 py-2 text-[13px] text-ink2"
					>
						<ArchiveIcon class="size-4 text-warn" /> This task is archived.
						<Button
							variant="ghost"
							size="sm"
							class="ml-auto"
							onclick={() =>
								void saveThenRefresh(
									() => app.api.tasks.restore(task.id),
									'Could not restore the task.'
								)}
						>
							Restore
						</Button>
					</div>
				{/if}
				<div class="grid gap-3">
					<div class="flex items-center gap-2 text-[12px] text-ink3">
						<TaskKindMenu {task} disabled={!canEdit} />
						<span class="tnum">{task.key}</span>
						{#if task.parent_task_id !== null}
							<a
								href={resolve('/(protected)/tasks/[taskId]', { taskId: task.parent_task_id })}
								class="inline-flex items-center gap-1 hover:text-ink"
							>
								<CornerLeftUpIcon class="size-3.5" /> Parent task
							</a>
						{/if}
					</div>
					<h1>
						<InlineText
							value={task.title}
							label="Task title"
							disabled={!canEdit}
							class="-mx-2 h-auto max-w-full text-[26px] leading-tight font-semibold text-ink hover:bg-hover"
							onSave={(title: string) => void change({ title }, 'Could not rename the task.')}
						/>
					</h1>
				</div>

				<TaskProperties
					{task}
					statuses={data.statuses}
					epics={data.epics}
					recurrence={data.recurrence}
					lists={data.lists}
					{today}
					{canEdit}
					planning={data.location?.space.isTeam === true}
				/>

				<section aria-label="Description" class="-mx-2 border-t border-line2 pt-4">
					<DescriptionEditor
						value={task.description}
						disabled={!canEdit}
						onSave={(description: string | null) =>
							void change({ description }, 'Could not save the description.')}
					/>
				</section>

				<TaskFields {task} fields={data.fields} {today} {canEdit} />

				<TaskSubtasks
					parent={task}
					subtasks={state.subtasks}
					statuses={data.statuses}
					{today}
					{canEdit}
				/>

				<TaskRelations
					taskId={task.id}
					workspaceId={task.workspace_id}
					relations={data.relations}
					{canEdit}
				/>

				<TaskChecklists taskId={task.id} checklists={data.checklists} {canEdit} />

				<TaskAttachments taskId={task.id} attachments={data.attachments} {canEdit} />

				<TaskGitHub taskId={task.id} links={data.links} {canEdit} />
			</div>
		</div>

		<aside
			class="flex min-h-0 flex-col border-t border-line2 bg-card2/25 xl:border-t-0 xl:border-l"
		>
			<TaskFeed
				{task}
				statuses={data.statuses}
				comments={data.comments}
				activity={data.activity}
				watchers={data.watchers}
				fields={data.fields}
				epics={data.epics}
			/>
		</aside>
	</div>
</div>
