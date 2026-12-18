<script lang="ts">
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import CreateDocDialog from './CreateDocDialog.svelte';

	// The shell's "New doc" dialog, opened from any ⋯ menu (space, folder, list, sprint) or the create menu by
	// setting `shell.newDoc` to where the doc goes.
	const shell = getShellState();
	const place = $derived(shell.newDoc);
	const space = $derived(
		place === null ? null : (shell.spaces.find((item) => item.id === place.spaceId) ?? null)
	);
</script>

{#if space !== null && place !== null}
	<CreateDocDialog
		bind:open={
			() => shell.newDoc !== null,
			(next: boolean) => {
				if (!next) shell.newDoc = null;
			}
		}
		{space}
		folders={space.folders}
		lists={space.lists}
		folderId={place.folderId ?? null}
		listId={place.listId}
		sprintId={place.sprintId}
	/>
{/if}
