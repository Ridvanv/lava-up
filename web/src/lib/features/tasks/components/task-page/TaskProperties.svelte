<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import CircleDotIcon from '@lucide/svelte/icons/circle-dot';
	import FlagIcon from '@lucide/svelte/icons/flag';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import HourglassIcon from '@lucide/svelte/icons/hourglass';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListIcon from '@lucide/svelte/icons/list';
	import RepeatIcon from '@lucide/svelte/icons/repeat';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import TagIcon from '@lucide/svelte/icons/tag';
	import TimerIcon from '@lucide/svelte/icons/timer';
	import UsersIcon from '@lucide/svelte/icons/users';
	import type { Component, Snippet } from 'svelte';
	import type {
		EpicResponse,
		RecurrenceResponse,
		StatusResponse,
		TaskGroupLinkResponse,
		TaskResponse
	} from '@lavaup/sdk/rest';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import AssigneesField from './fields/AssigneesField.svelte';
	import DatesField from './fields/DatesField.svelte';
	import EpicField from './fields/EpicField.svelte';
	import EstimateField from './fields/EstimateField.svelte';
	import ListsField from './fields/ListsField.svelte';
	import PointsField from './fields/PointsField.svelte';
	import PriorityField from './fields/PriorityField.svelte';
	import RepeatField from './fields/RepeatField.svelte';
	import SprintField from './fields/SprintField.svelte';
	import StatusField from './fields/StatusField.svelte';
	import TagsField from './fields/TagsField.svelte';
	import TrackTimeField from './fields/TrackTimeField.svelte';

	// ClickUp's property grid: two columns of "icon + label | value", every value editable in place.
	// Sprint, epic and repeat belong to top-level tasks (subtasks follow their parent).
	type Props = {
		task: TaskResponse;
		statuses: readonly StatusResponse[];
		epics: readonly EpicResponse[];
		recurrence: RecurrenceResponse | null;
		lists: readonly TaskGroupLinkResponse[];
		today: string;
		canEdit: boolean;
		/** A team planning item: planning has no sprints, epics or story points. */
		planning?: boolean;
	};
	let {
		task,
		statuses,
		epics,
		recurrence,
		lists,
		today,
		canEdit,
		planning = false
	}: Props = $props();

	const user = getUserProvider();
	const disabled = $derived(!canEdit);
	const topLevel = $derived(task.parent_task_id === null);
	const canPlan = $derived(user.can('backlog.manage'));
</script>

{#snippet property(icon: Component, label: string, value: Snippet)}
	{@const Icon = icon}
	<div class="grid min-h-9 grid-cols-[9.5rem_minmax(0,1fr)] items-center gap-2">
		<span class="flex items-center gap-2 text-[13px] text-ink3">
			<Icon class="size-4 shrink-0" />{label}
		</span>
		<div class="min-w-0">{@render value()}</div>
	</div>
{/snippet}

{#snippet status()}<StatusField {task} {statuses} {disabled} />{/snippet}
{#snippet assignees()}<AssigneesField {task} {disabled} />{/snippet}
{#snippet dates()}<DatesField {task} {today} {disabled} />{/snippet}
{#snippet priority()}<PriorityField {task} {disabled} />{/snippet}
{#snippet estimate()}<EstimateField {disabled} />{/snippet}
{#snippet points()}<PointsField {task} {disabled} />{/snippet}
{#snippet track()}<TrackTimeField />{/snippet}
{#snippet tags()}<TagsField {task} {disabled} />{/snippet}
{#snippet sprint()}<SprintField {task} disabled={!canPlan} />{/snippet}
{#snippet epic()}<EpicField {task} {epics} disabled={!canPlan} />{/snippet}
{#snippet repeat()}<RepeatField {task} {recurrence} {disabled} />{/snippet}
{#snippet inLists()}<ListsField
		{task}
		links={lists}
		disabled={!user.can('groups.manage')}
	/>{/snippet}

<div class="grid gap-x-10 gap-y-0.5 lg:grid-cols-2">
	{@render property(CircleDotIcon, 'Status', status)}
	{@render property(UsersIcon, 'Assignees', assignees)}
	{@render property(CalendarIcon, 'Dates', dates)}
	{@render property(FlagIcon, 'Priority', priority)}
	{@render property(HourglassIcon, 'Time estimate', estimate)}
	{#if !planning}{@render property(HexagonIcon, 'Sprint points', points)}{/if}
	{@render property(TimerIcon, 'Track time', track)}
	{@render property(TagIcon, 'Tags', tags)}
	{#if topLevel && !planning}
		{@render property(ZapIcon, 'Sprint', sprint)}
		{@render property(LayersIcon, 'Epic', epic)}
	{/if}
	{#if topLevel}{@render property(RepeatIcon, 'Repeat', repeat)}{/if}
	{@render property(ListIcon, 'Lists', inLists)}
</div>
