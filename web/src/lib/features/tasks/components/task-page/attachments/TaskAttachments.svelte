<script lang="ts">
	import type { AttachmentResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import * as FileUpload from '#lib/components/custom/file-upload/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { refreshAll } from '$app/navigation';
	import { saveThenRefresh } from '../save-then-refresh';
	import AttachmentCard from './AttachmentCard.svelte';

	// The task's files (ClickUp): a drop zone ("Drop files here or browse") and a grid of cards. Each file is
	// its own upload (the raw file is the body); a failed one gets its own toast with the backend's reason.
	type Props = { taskId: string; attachments: readonly AttachmentResponse[]; canEdit: boolean };
	let { taskId, attachments, canEdit }: Props = $props();

	const app = getAppProvider();
	let uploading = $state(0);
	/** Files on the task itself; files of comments stay with their comment. */
	const own = $derived(attachments.filter((item) => item.comment_id === null));

	async function upload(files: File[]): Promise<void> {
		uploading += files.length;
		await Promise.all(
			files.map(async (file) => {
				try {
					await app.api.attachments.uploadToTask(
						taskId,
						file,
						file.type === '' ? 'application/octet-stream' : file.type,
						{ filename: file.name }
					);
				} catch (problem) {
					toast.error(`${file.name}: ${describeApiError(problem, 'Could not upload the file.')}`);
				} finally {
					uploading -= 1;
				}
			})
		);
		await refreshAll();
	}
</script>

<section aria-label="Attachments" class="grid gap-2">
	<h2 class="flex items-center gap-2 text-[14px] font-semibold text-ink">
		Attachments <span class="text-[12px] font-normal text-ink3 tnum">{own.length}</span>
	</h2>
	{#if canEdit}
		<FileUpload.Root onFilesSelected={(files: File[]) => void upload(files)}>
			<FileUpload.Dropzone size="sm" aria-label="Upload files">
				{#if uploading > 0}
					Uploading {uploading} file{uploading === 1 ? '' : 's'}…
				{:else}
					<span>Drop files here or <span class="text-ink2 underline">browse</span></span>
				{/if}
			</FileUpload.Dropzone>
		</FileUpload.Root>
	{/if}
	{#if own.length > 0}
		<div class="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-2">
			{#each own as attachment (attachment.id)}
				<AttachmentCard
					{attachment}
					{canEdit}
					onDelete={() =>
						void saveThenRefresh(
							() => app.api.attachments.delete(attachment.id),
							'Could not delete the file.'
						)}
				/>
			{/each}
		</div>
	{:else if !canEdit}
		<p class="text-[12.5px] text-ink3">No attachments.</p>
	{/if}
</section>
