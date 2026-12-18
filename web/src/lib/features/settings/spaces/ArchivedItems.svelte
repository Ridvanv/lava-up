<script lang="ts">
	import ArchiveRestoreIcon from '@lucide/svelte/icons/archive-restore';
	import FolderIcon from '@lucide/svelte/icons/folder';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import type { FolderResponse, GroupResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingsCard from '../SettingsCard.svelte';

	type Props = {
		lists: readonly GroupResponse[];
		folders: readonly FolderResponse[];
		onRestored: () => Promise<void>;
	};
	let { lists, folders, onRestored }: Props = $props();

	const api = getAppProvider().api;
	let busy = $state<string | null>(null);

	async function restore(id: string, name: string, work: () => Promise<unknown>): Promise<void> {
		busy = id;
		try {
			await work();
			toast.success(`${name} restored`);
			await onRestored();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not restore.'));
		} finally {
			busy = null;
		}
	}

	const day = (iso: string | null) =>
		iso === null ? '' : new Date(iso).toLocaleDateString(undefined, { dateStyle: 'medium' });
</script>

<SettingsCard
	title="Archive"
	description="Archived folders and lists are hidden from the sidebar and search. Restore brings them back with their tasks."
>
	{#if lists.length === 0 && folders.length === 0}
		<p class="text-[13px] text-ink3">Nothing is archived in this space.</p>
	{:else}
		<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
			{#each folders as folder (folder.id)}
				<li class="flex items-center gap-2.5 px-3 py-2 text-[13px]">
					<FolderIcon class="size-4 text-ink3" />
					<span class="flex-1 text-ink">{folder.name}</span>
					<span class="text-[12px] text-ink3">Archived {day(folder.archived_at)}</span>
					<Button
						variant="ghost"
						size="sm"
						disabled={busy !== null}
						onclick={() =>
							void restore(folder.id, folder.name, () =>
								api.workspaces.restoreFoldersRestore(folder.id)
							)}
					>
						<ArchiveRestoreIcon /> Restore
					</Button>
				</li>
			{/each}
			{#each lists as list (list.id)}
				<li class="flex items-center gap-2.5 px-3 py-2 text-[13px]">
					<ListTodoIcon class="size-4 text-ink3" />
					<span class="flex-1 text-ink">
						{list.name} <span class="text-ink3">· {list.key}</span>
					</span>
					<span class="text-[12px] text-ink3">Archived {day(list.archived_at)}</span>
					<Button
						variant="ghost"
						size="sm"
						disabled={busy !== null}
						onclick={() => void restore(list.id, list.name, () => api.groups.restore(list.id))}
					>
						<ArchiveRestoreIcon /> Restore
					</Button>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
