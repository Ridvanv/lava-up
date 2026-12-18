<script lang="ts">
	import CrownIcon from '@lucide/svelte/icons/crown';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import StarIcon from '@lucide/svelte/icons/star';
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import type { SprintResponse, StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import AutomatePopover from '#lib/features/tasks/components/automate/AutomatePopover.svelte';
	import UserProfileTrigger from '#lib/features/people/UserProfileTrigger.svelte';
	import { getSprintContext } from '../sprint-context';
	import SprintBreadcrumb from './SprintBreadcrumb.svelte';
	import SprintDatesPopover from './SprintDatesPopover.svelte';
	import SprintManageMenu from './SprintManageMenu.svelte';
	import SprintPointsPopover from './SprintPointsPopover.svelte';
	import SprintShare from './SprintShare.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { projectDocsHref } from '#lib/features/docs/doc-links.js';
	import { cn } from '#lib/utils.js';
	import type { FolderNode, ListNode, SpaceNode } from '../space-tree';

	type Props = {
		sprint: SprintResponse;
		location: { space: SpaceNode; folder: FolderNode | null; list: ListNode } | null;
		notEstimated: number;
		favorite: boolean;
		onToggleFavorite: () => void;
		tasks: readonly TaskResponse[];
		statuses: readonly StatusResponse[];
	};
	let { sprint, location, notEstimated, favorite, onToggleFavorite, tasks, statuses }: Props =
		$props();

	const STATE = {
		planned: { label: 'Planned', dot: 'bg-ink3', category: 'not_started' },
		active: { label: 'In progress', dot: 'bg-info', category: 'active' },
		completed: { label: 'Completed', dot: 'bg-ok', category: 'completed' }
	} as const;
	const state = $derived(STATE[sprint.status]);
	const { view } = getSprintContext();
	const sep = 'text-ink3';
	/** Every metadata part is clickable: the same quiet hover box for each. */
	const part =
		'-mx-1 inline-flex h-auto min-w-0 text-[13px] font-normal text-ink2 cursor-pointer items-center gap-1.5 rounded-md px-1 py-0.5 outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover data-[state=open]:text-ink';
</script>

<!-- Page header: breadcrumb with type icons, favourite star, sprint metadata. -->
<header class="flex flex-wrap items-center gap-x-3 gap-y-2 px-6 pt-3">
	<SprintBreadcrumb {sprint} {location} />
	<Button
		variant="ghost"
		size="icon-sm"
		aria-pressed={favorite}
		aria-label={favorite ? 'Remove from favorites' : 'Add to favorites'}
		onclick={onToggleFavorite}
	>
		<StarIcon class={cn(favorite ? 'fill-warn text-warn' : 'text-ink2')} />
	</Button>
	<div class="flex flex-wrap items-center gap-2 text-[13px] text-ink2">
		<SprintManageMenu
			{sprint}
			{tasks}
			triggerClass={cn(
				part,
				'disabled:cursor-default disabled:opacity-100 disabled:hover:bg-transparent'
			)}
			triggerLabel={`Sprint ${state.label}: start or complete it`}
		>
			{#snippet trigger()}
				<span class={cn('size-2 rounded-full', state.dot)}></span>{state.label}
			{/snippet}
		</SprintManageMenu>
		<span class={sep}>·</span>
		<SprintDatesPopover {sprint} class={cn(part, 'tnum')} />
		<span class={sep}>·</span>
		<SprintPointsPopover {tasks} {view} class={cn(part, 'tnum')} />
		{#if sprint.lead !== null}
			<span class={sep}>·</span>
			<UserProfileTrigger person={sprint.lead} class={cn(part, 'rounded-md')}>
				<CrownIcon class="size-3.5 fill-warn/30 text-warn" aria-label="Sprint lead" />
				<UserAvatar userId={sprint.lead.user_id} name={sprint.lead.display_name} size="sm" />
				<span class="text-ink">{sprint.lead.display_name}</span>
			</UserProfileTrigger>
		{/if}
		{#if notEstimated > 0}
			<span class={sep}>·</span>
			<Button
				variant="ghost"
				class={cn(
					part,
					'text-warn tnum hover:text-warn',
					view.filter === 'unestimated' && 'bg-warn/15'
				)}
				aria-pressed={view.filter === 'unestimated'}
				title="Show only tasks without an estimate"
				onclick={() => view.toggleFilter('unestimated')}
			>
				<TriangleAlertIcon class="size-3.5" />{notEstimated} not est
			</Button>
		{/if}
	</div>
	<div class="ml-auto flex items-center gap-1">
		{#if location !== null}
			<Button
				variant="ghost"
				size="sm"
				class="text-ink2"
				href={projectDocsHref(location.space.id, sprint.group_id, sprint.id)}
				title="This sprint's docs: plans, notes and retros"
			>
				<FileTextIcon /> Docs
			</Button>
		{/if}
		<AutomatePopover groupId={sprint.group_id} {statuses} sprintId={sprint.id} />
		<SprintShare {sprint} />
		<SprintManageMenu {sprint} {tasks} />
	</div>
</header>
