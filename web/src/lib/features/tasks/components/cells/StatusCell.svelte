<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import { toast } from 'svelte-sonner';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../../task-actions.svelte';
	import { CELL_TRIGGER } from './cell-classes';

	/** `pill`: the Status column. `icon`: the status circle in front of the task name (ClickUp). */
	type Props = {
		task: TaskResponse;
		statuses: readonly StatusResponse[];
		variant?: 'pill' | 'icon';
	};
	let { task, statuses, variant = 'pill' }: Props = $props();

	const actions = getTaskActions();
	const pill = (color: string) =>
		`color: ${color}; background: color-mix(in oklch, ${color} 18%, transparent)`;

	function save(status: StatusResponse): void {
		actions
			.setStatus(task, status)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the status.'))
			);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={variant === 'pill'
			? CELL_TRIGGER
			: 'flex size-6 shrink-0 items-center justify-center rounded-md outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none data-[state=open]:bg-hover'}
		aria-label={`Status of ${task.key}: ${task.status.name}`}
		title={variant === 'icon' ? task.status.name : undefined}
		disabled={statuses.length === 0}
	>
		{#if variant === 'pill'}
			<span
				class="inline-flex max-w-full items-center truncate rounded px-1.5 py-0.5 text-[11px] font-semibold uppercase"
				style={pill(task.status.color)}
			>
				{task.status.name}
			</span>
		{:else}
			<StatusIcon category={task.status.category} color={task.status.color} />
		{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-48">
		{#each statuses as status (status.id)}
			<DropdownMenu.Item onSelect={() => save(status)}>
				<StatusIcon category={status.category} color={status.color} />{status.name}
				{#if status.id === task.status.id}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</DropdownMenu.Item>
		{/each}
	</DropdownMenu.Content>
</DropdownMenu.Root>
