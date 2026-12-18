<script lang="ts">
	import GitForkIcon from '@lucide/svelte/icons/git-fork';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { getTaskActions } from '#lib/features/tasks/task-actions.svelte.js';
	import { describeApiError } from '../describe-error';

	// Shows every task's subtasks under it, or hides them all. Rows can still expand one at a time.
	type Props = { tasks: readonly TaskResponse[] };
	let { tasks }: Props = $props();

	const actions = getTaskActions();
	const shown = $derived(actions.expanded.length > 0);

	function toggle(): void {
		actions
			.setAllSubtasks(tasks, !shown)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not load the subtasks.'))
			);
	}
</script>

<Button
	variant="ghost"
	size="icon-sm"
	class="text-ink2 aria-pressed:bg-lava/15 aria-pressed:text-lava2"
	aria-label={shown ? 'Hide subtasks' : 'Show subtasks'}
	aria-pressed={shown}
	title={shown ? 'Hide subtasks' : 'Show subtasks'}
	onclick={toggle}
>
	<GitForkIcon />
</Button>
