<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import LayersIcon from '@lucide/svelte/icons/layers';
	import ListIcon from '@lucide/svelte/icons/list';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';
	import type { DeliveryScope } from './delivery-scope.svelte.js';

	let { scope }: { scope: DeliveryScope } = $props();
	const NO_FOLDER = '__none';
	const SPRINT_TONE = {
		active: 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400',
		planned: 'bg-sky-500/10 text-sky-700 dark:text-sky-400',
		completed: 'bg-ink3/10 text-ink3'
	} as const;
</script>

{#snippet picker(
	label: string,
	Icon: typeof FolderIcon,
	value: string,
	items: { id: string; name: string }[],
	onPick: (id: string) => void,
	empty: string
)}
	<div class="flex min-w-0 flex-col gap-1.5">
		<span class="text-[11.5px] font-medium text-ink3">{label}</span>
		<Select.Root type="single" {value} onValueChange={onPick} disabled={items.length === 0}>
			<Select.Trigger
				class="h-9 w-full min-w-0 rounded-lg border-line bg-app text-[13px]"
				aria-label={label}
			>
				<span class="flex min-w-0 items-center gap-2">
					<Icon class="size-3.5 shrink-0 text-ink3" />
					<span class="truncate">{items.find((item) => item.id === value)?.name ?? empty}</span>
				</span>
			</Select.Trigger>
			<Select.Content>
				{#each items as item (item.id)}
					<Select.Item value={item.id} label={item.name}>{item.name}</Select.Item>
				{/each}
			</Select.Content>
		</Select.Root>
	</div>
{/snippet}

<div class="grid grid-cols-3 gap-2">
	{@render picker(
		'Space',
		LayersIcon,
		scope.spaceId ?? '',
		scope.spaces.map((space) => ({ id: space.id, name: space.name })),
		(id) => scope.pickSpace(id),
		'Choose a space'
	)}
	{@render picker(
		'Project',
		FolderIcon,
		scope.projectId ?? NO_FOLDER,
		scope.projects.map((project) => ({ id: project.id ?? NO_FOLDER, name: project.name })),
		(id) => scope.pickProject(id === NO_FOLDER ? null : id),
		'No projects'
	)}
	{@render picker(
		'List',
		ListIcon,
		scope.listId ?? '',
		scope.lists.map((list) => ({ id: list.id, name: list.name })),
		(id) => void scope.pickList(id),
		'No lists'
	)}
</div>

<div class="flex flex-col gap-1.5">
	<div class="flex items-baseline justify-between">
		<span class="text-[11.5px] font-medium text-ink3">Sprints and backlog</span>
		<span class="text-[11.5px] text-ink3">
			{scope.sprintIds.length + (scope.backlog ? 1 : 0)} selected
		</span>
	</div>
	<div class="max-h-56 overflow-y-auto rounded-lg border border-line bg-app">
		{#each scope.sprints.toReversed() as sprint (sprint.id)}
			<label
				class="flex cursor-pointer items-center gap-3 border-b border-line2 px-3 py-2 last:border-b-0 hover:bg-hover"
			>
				<Checkbox
					checked={scope.sprintIds.includes(sprint.id)}
					onCheckedChange={() => scope.toggleSprint(sprint.id)}
				/>
				<span class="min-w-0 flex-1 truncate text-[13px] text-ink">{sprint.name}</span>
				<span class="text-[11.5px] text-ink3 tabular-nums">{sprint.taskCount} tasks</span>
				<span
					class={cn(
						'rounded-full px-2 py-0.5 text-[10.5px] font-medium capitalize',
						SPRINT_TONE[sprint.status]
					)}
				>
					{sprint.status}
				</span>
			</label>
		{/each}
		<label class="flex cursor-pointer items-center gap-3 px-3 py-2 hover:bg-hover">
			<Checkbox bind:checked={scope.backlog} />
			<ArchiveIcon class="size-3.5 text-ink3" />
			<span class="flex-1 text-[13px] text-ink">Backlog</span>
			<span class="text-[11.5px] text-ink3">Tasks in no sprint</span>
		</label>
	</div>
</div>

<div class="flex flex-col gap-1.5">
	<span class="text-[11.5px] font-medium text-ink3">Statuses to include</span>
	{#if scope.statusError !== null}
		<p class="text-[12px] text-red-500">{scope.statusError}</p>
	{:else}
		<div class="flex flex-wrap gap-1.5">
			{#each scope.statuses as status (status.id)}
				{@const on = scope.statusIds.includes(status.id)}
				<Button
					variant="outline"
					size="sm"
					aria-pressed={on}
					class={cn(
						'h-7 gap-1.5 rounded-full border-line bg-app px-2.5 text-[12px] font-normal text-ink3',
						on && 'border-ink3/40 bg-card2 text-ink'
					)}
					onclick={() => scope.toggleStatus(status.id)}
				>
					<span class="size-2 rounded-full" style:background-color={status.color}></span>
					{status.name}
				</Button>
			{/each}
		</div>
		<p class="text-[11.5px] text-ink3">
			Done and acceptance statuses are picked for you; work notes are written when a task moves into
			them.
		</p>
	{/if}
</div>
