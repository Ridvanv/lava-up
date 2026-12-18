<script lang="ts">
	import TagIcon from '@lucide/svelte/icons/tag';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import TagOptions from './TagOptions.svelte';

	let { task }: { task: TaskResponse } = $props();
</script>

<Popover.Root>
	<Popover.Trigger
		class="flex size-6 items-center justify-center rounded-md text-ink3 hover:bg-hover hover:text-ink data-[state=open]:bg-hover data-[state=open]:text-ink"
		aria-label={`Tags of ${task.key}`}
	>
		<TagIcon class="size-3.5" />
	</Popover.Trigger>
	<Popover.Content align="start" class="w-64 p-0">
		<TagOptions {task} />
	</Popover.Content>
</Popover.Root>
