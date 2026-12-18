<script lang="ts">
	import type {
		ActivityResponse,
		CommentResponse,
		EpicResponse,
		FieldResponse,
		StatusResponse,
		TaskResponse,
		WatcherResponse
	} from '@lavaup/sdk/rest';
	import { tick } from 'svelte';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import type { ActivityLookup } from '../../activity-text';
	import { getTaskActions } from '../../task-actions.svelte';
	import { buildFeed, type FeedFilter } from '../../task-feed';
	import CommentComposer from './feed/CommentComposer.svelte';
	import FeedActivity from './feed/FeedActivity.svelte';
	import FeedComment from './feed/FeedComment.svelte';
	import WatchersButton from './feed/WatchersButton.svelte';
	import WorkLog from './WorkLog.svelte';

	// The right-hand panel (ClickUp): All / Comments / Activity tabs over one timeline grouped by day,
	// newest at the bottom next to the comment box.
	type Props = {
		task: TaskResponse;
		statuses: readonly StatusResponse[];
		comments: readonly CommentResponse[];
		activity: readonly ActivityResponse[];
		watchers: readonly WatcherResponse[];
		fields: readonly FieldResponse[];
		epics: readonly EpicResponse[];
	};
	let { task, statuses, comments, activity, watchers, fields, epics }: Props = $props();

	const actions = getTaskActions();
	const user = getUserProvider();
	const shell = getShellState();
	let filter = $state<FeedFilter | 'work-log'>('all');
	let noteCount = $state(0);
	let scroller = $state<HTMLElement | null>(null);

	const days = $derived(buildFeed(comments, activity, filter === 'work-log' ? 'all' : filter));
	const lookup = $derived<ActivityLookup>({
		statuses: new Map(
			statuses.map((status) => [status.id, { label: status.name, color: status.color }])
		),
		people: new Map([
			...(actions.members[task.group_id] ?? []).map(
				(member) => [member.user_id, member.display_name] as const
			),
			...task.assignees.map((person) => [person.user_id, person.display_name] as const)
		]),
		fields: new Map(fields.map((field) => [field.id, field.name])),
		sprints: new Map(shell.sprintsOf(task.group_id).map((sprint) => [sprint.id, sprint.name])),
		epics: new Map(epics.map((epic) => [epic.id, { label: epic.name, color: epic.color }])),
		tags: new Map(
			[...(actions.tags[task.workspace_id] ?? []), ...task.tags].map((tag) => [
				tag.id,
				{ label: tag.name, color: tag.color }
			])
		)
	});
	const TABS: readonly { value: FeedFilter | 'work-log'; label: string; count: () => number }[] = [
		{ value: 'all', label: 'All', count: () => 0 },
		{ value: 'comments', label: 'Comments', count: () => comments.length },
		{ value: 'activity', label: 'Activity', count: () => activity.length },
		{ value: 'work-log', label: 'Work log', count: () => noteCount }
	];

	// Names for ids in the history (assignees and tags that are no longer on the task).
	$effect(() => {
		void actions.loadMembers(task.group_id).catch(() => undefined);
		void actions.loadTags(task.workspace_id).catch(() => undefined);
	});

	// Like a chat: open at the newest entry, and follow new ones.
	$effect(() => {
		const newest = days.at(-1)?.entries.at(-1)?.id;

		if (newest !== undefined)
			void tick().then(() => scroller?.scrollTo({ top: scroller.scrollHeight }));
	});
</script>

<Tabs.Root bind:value={filter} class="flex h-full min-h-0 flex-col gap-0">
	<div class="flex items-center justify-between border-b border-line2 px-5 pt-2">
		<Tabs.List class="border-b-0">
			{#each TABS as tab (tab.value)}
				<Tabs.Trigger value={tab.value}>
					{tab.label}
					{#if tab.count() > 0}<span class="text-[11px] text-ink3 tnum">{tab.count()}</span>{/if}
				</Tabs.Trigger>
			{/each}
		</Tabs.List>
		<WatchersButton taskId={task.id} groupId={task.group_id} {watchers} />
	</div>

	{#if filter === 'work-log'}
		<div class="min-h-0 flex-1">
			<WorkLog
				taskId={task.id}
				version={`${task.status.id}:${task.updated_at}`}
				onCount={(count: number) => (noteCount = count)}
			/>
		</div>
	{:else}
		<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
			{#each days as day (day.day)}
				<div class="my-3 flex items-center gap-3 text-[11.5px] text-ink3 first:mt-0">
					<span class="h-px flex-1 bg-line2"></span>
					<span class="rounded-full border border-line2 px-2.5 py-0.5">{day.label}</span>
					<span class="h-px flex-1 bg-line2"></span>
				</div>
				<ol class="grid gap-3">
					{#each day.entries as entry (entry.id)}
						<li>
							{#if entry.kind === 'comment'}
								<FeedComment
									comment={entry.comment}
									mine={entry.comment.author?.user_id === user.me?.id}
								/>
							{:else}
								<FeedActivity event={entry.event} {lookup} />
							{/if}
						</li>
					{/each}
				</ol>
			{:else}
				<p class="py-10 text-center text-[12.5px] text-ink3">
					{filter === 'comments' ? 'No comments yet.' : 'Nothing here yet.'}
				</p>
			{/each}
		</div>

		<div class="border-t border-line2 p-3">
			<CommentComposer taskId={task.id} groupId={task.group_id} />
		</div>
	{/if}
</Tabs.Root>
