<script lang="ts">
	import type { SprintResponse } from '@lavaup/sdk/rest';
	import SharePopover from '#lib/features/sharing/SharePopover.svelte';

	// ClickUp's "Share" for a sprint: read at /share/sprint/<id>, opened by members at /sprints/<id>.
	type Props = { sprint: SprintResponse };
	let { sprint }: Props = $props();
</script>

<SharePopover
	resourceType="sprint"
	resourceId={sprint.id}
	sharePath={`/share/sprint/${sprint.id}`}
	memberPath={`/sprints/${sprint.id}`}
	noun="sprint"
/>
