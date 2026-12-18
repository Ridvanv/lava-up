<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import CircleDotIcon from '@lucide/svelte/icons/circle-dot';
	import DiamondIcon from '@lucide/svelte/icons/diamond';
	import type { TaskKind, TaskResponse } from '@lavaup/sdk/rest';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { saveThenRefresh } from './save-then-refresh';

	// The task type chip (ClickUp's "Task type"): a task or a milestone (a dated checkpoint, drawn as ◆).
	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const app = getAppProvider();
	const TASK = { kind: 'task', label: 'Task', icon: CircleDotIcon } as const;
	const MILESTONE = { kind: 'milestone', label: 'Milestone', icon: DiamondIcon } as const;
	const KINDS = [TASK, MILESTONE];
	const current = $derived(task.kind === 'milestone' ? MILESTONE : TASK);

	function choose(kind: TaskKind): void {
		if (kind === task.kind) return;
		void saveThenRefresh(
			() => app.api.tasks.update(task.id, { kind }),
			'Could not change the task type.'
		);
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class="inline-flex h-6 items-center gap-1.5 rounded-md border border-line px-2 text-ink2 hover:bg-hover data-[state=open]:bg-hover"
		aria-label="Task type"
		{disabled}
	>
		<current.icon class="size-3" />{current.label}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="start" class="w-44">
		{#each KINDS as item (item.kind)}
			<DropdownMenu.Item onSelect={() => choose(item.kind)}>
				<item.icon />{item.label}
				{#if item.kind === task.kind}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</DropdownMenu.Item>
		{/each}
	</DropdownMenu.Content>
</DropdownMenu.Root>
