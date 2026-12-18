<script lang="ts">
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import SharePopover from '#lib/features/sharing/SharePopover.svelte';

	// ClickUp's "Share" for a task: read at /share/task/<id>, opened by members at /tasks/<id>.
	type Props = { task: TaskResponse };
	let { task }: Props = $props();
</script>

<SharePopover
	resourceType="task"
	resourceId={task.id}
	sharePath={`/share/task/${task.id}`}
	memberPath={`/tasks/${task.id}`}
	noun="task"
/>
