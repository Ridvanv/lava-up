<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import TaskMenuItems from './TaskMenuItems.svelte';

	type Props = { task: TaskResponse; statuses?: readonly StatusResponse[]; onRename: () => void };
	let { task, statuses, onRename }: Props = $props();
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="flex size-7 items-center justify-center rounded-md text-ink3 opacity-0 group-hover/row:opacity-100 hover:bg-hover hover:text-ink focus-visible:opacity-100 data-[state=open]:bg-hover data-[state=open]:opacity-100"
		aria-label={`More actions for ${task.key}`}
	>
		<EllipsisIcon class="size-4" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-56">
		<TaskMenuItems kind="dropdown" {task} {statuses} {onRename} />
	</DropdownMenu.Content>
</DropdownMenu.Root>
