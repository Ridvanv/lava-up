<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import { toast } from 'svelte-sonner';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../../task-actions.svelte';

	// ClickUp's status control: the solid status pill (opens the list), an arrow that moves the task to the
	// next status, and a check that completes it (or reopens a completed task).
	type Props = { task: TaskResponse; statuses: readonly StatusResponse[]; disabled?: boolean };
	let { task, statuses, disabled = false }: Props = $props();

	const actions = getTaskActions();
	const ordered = $derived(
		statuses
			.filter((status) => status.archived_at === null)
			.toSorted((left, right) => left.position - right.position)
	);
	const index = $derived(ordered.findIndex((status) => status.id === task.status.id));
	const next = $derived(index === -1 ? undefined : ordered[index + 1]);
	const completed = $derived(task.status.category === 'completed');
	const done = $derived(ordered.find((status) => status.category === 'completed'));
	const reopen = $derived(
		ordered.find((status) => status.is_default) ??
			ordered.find((status) => status.category === 'not_started')
	);

	function save(status: StatusResponse | undefined): void {
		if (status === undefined) return;
		actions
			.setStatus(task, status)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the status.'))
			);
	}
</script>

<div class="flex items-center gap-1.5">
	<div
		class="flex h-6 items-stretch overflow-hidden rounded"
		style={`background: ${task.status.color}`}
	>
		<DropdownMenu.Root>
			<DropdownMenu.Trigger
				class="flex cursor-pointer items-center px-2 text-[11px] font-semibold tracking-wide text-white uppercase outline-none hover:brightness-110 focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none"
				aria-label={`Status: ${task.status.name}`}
				{disabled}
			>
				{task.status.name}
			</DropdownMenu.Trigger>
			<DropdownMenu.Content align="start" class="w-52">
				{#each ordered as status (status.id)}
					<DropdownMenu.Item onSelect={() => save(status)}>
						<StatusIcon category={status.category} color={status.color} />{status.name}
						{#if status.id === task.status.id}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
					</DropdownMenu.Item>
				{/each}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
		<Button
			variant="ghost"
			class="h-6 min-w-0 rounded-none border-l border-black/20 px-1 text-white hover:bg-black/15 hover:text-white active:translate-y-0 dark:hover:bg-black/15"
			aria-label={next === undefined ? 'No next status' : `Move to ${next.name}`}
			title={next === undefined ? undefined : `Next: ${next.name}`}
			disabled={disabled || next === undefined}
			onclick={() => save(next)}
		>
			<ChevronRightIcon class="size-3.5" strokeWidth={2.5} />
		</Button>
	</div>
	<Button
		variant="ghost"
		class={cn(
			'size-6 min-w-0 rounded border border-line p-0 text-ink3 hover:text-ok active:translate-y-0',
			completed && 'border-ok bg-ok text-white hover:bg-ok/85 hover:text-white dark:hover:bg-ok/85'
		)}
		aria-label={completed ? 'Reopen task' : 'Mark complete'}
		title={completed ? 'Reopen' : 'Mark complete'}
		aria-pressed={completed}
		disabled={disabled || (completed ? reopen === undefined : done === undefined)}
		onclick={() => save(completed ? reopen : done)}
	>
		<CheckIcon class="size-3.5" strokeWidth={2.5} />
	</Button>
</div>
