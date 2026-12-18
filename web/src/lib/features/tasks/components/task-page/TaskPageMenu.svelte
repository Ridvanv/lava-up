<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import UndoIcon from '@lucide/svelte/icons/undo-2';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { copyText } from '#lib/clipboard.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { saveThenRefresh } from './save-then-refresh';

	// The task's ⋯ menu: copy the key or id, archive or restore, and delete (asks first; cannot be undone).
	type Props = { task: TaskResponse; onDeleted: () => void };
	let { task, onDeleted }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	let confirming = $state(false);
	let deleting = $state(false);

	const copy = (text: string, what: string) =>
		void copyText(text).then(
			() => toast.success(`${what} copied`),
			() => toast.error(`Could not copy the ${what.toLowerCase()}`)
		);
	const archive = () =>
		void saveThenRefresh(
			() =>
				task.archived_at === null ? app.api.tasks.archive(task.id) : app.api.tasks.restore(task.id),
			task.archived_at === null ? 'Could not archive the task.' : 'Could not restore the task.'
		);

	async function remove(): Promise<void> {
		deleting = true;
		try {
			await app.api.tasks.deleteTasks(task.id);
			confirming = false;
			toast.success(`${task.key} deleted`);
			onDeleted();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not delete the task.'));
		} finally {
			deleting = false;
		}
	}
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="icon" aria-label="Task actions" {...props}>
				<EllipsisIcon class="size-4" />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-52">
		<DropdownMenu.Item onSelect={() => copy(task.key, 'Key')}>
			<CopyIcon /> Copy key
		</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={() => copy(task.id, 'ID')}><CopyIcon /> Copy ID</DropdownMenu.Item>
		{#if user.can('tasks.manage')}
			<DropdownMenu.Separator />
			<DropdownMenu.Item onSelect={archive}>
				{#if task.archived_at === null}<ArchiveIcon /> Archive{:else}<UndoIcon /> Restore{/if}
			</DropdownMenu.Item>
		{/if}
		{#if user.can('tasks.delete')}
			<DropdownMenu.Item variant="destructive" onSelect={() => (confirming = true)}>
				<Trash2Icon /> Delete
			</DropdownMenu.Item>
		{/if}
	</DropdownMenu.Content>
</DropdownMenu.Root>

<Dialog.Root bind:open={confirming}>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>Delete {task.key}?</Dialog.Title>
			<Dialog.Description>
				“{task.title}” is deleted for good. Archive it instead if you may need it again.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="ghost" onclick={() => (confirming = false)}>Cancel</Button>
			<Button variant="destructive" disabled={deleting} onclick={() => void remove()}>
				Delete task
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
