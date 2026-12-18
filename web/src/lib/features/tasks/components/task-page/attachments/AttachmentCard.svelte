<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { AttachmentResponse } from '@lavaup/sdk/rest';
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { fileExtension, formatBytes } from '../../../file-size';

	// One attachment as a card (ClickUp): an image preview or the file type, then name and size.
	// Clicking downloads it; the trash button (on hover) deletes it.
	type Props = { attachment: AttachmentResponse; canEdit: boolean; onDelete: () => void };
	let { attachment, canEdit, onDelete }: Props = $props();

	const app = getAppProvider();
	const isImage = $derived(attachment.content_type.startsWith('image/'));
	let preview = $state<string | null>(null);

	onMount(() => {
		if (!isImage) return;
		let url: string | null = null;
		let alive = true;

		void app.api.attachments
			.content(attachment.id)
			.then((file) => {
				if (!alive) return;
				url = URL.createObjectURL(file.blob);
				preview = url;
			})
			.catch(() => undefined);

		return () => {
			alive = false;
			if (url !== null) URL.revokeObjectURL(url);
		};
	});

	async function download(): Promise<void> {
		try {
			const file = await app.api.attachments.content(attachment.id);
			const url = URL.createObjectURL(file.blob);
			const link = document.createElement('a');

			link.href = url;
			link.download = attachment.filename;
			link.click();
			setTimeout(() => URL.revokeObjectURL(url), 1000);
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not download the file.'));
		}
	}
</script>

<Card.Root class="group/file relative gap-0 overflow-hidden bg-card2/40 py-0 ring-line">
	<Button
		variant="ghost"
		class="flex h-auto w-full flex-col items-stretch gap-0 rounded-none p-0 font-normal hover:bg-hover/60 active:translate-y-0"
		aria-label={`Download ${attachment.filename}`}
		onclick={() => void download()}
	>
		<span class="flex h-24 items-center justify-center overflow-hidden bg-app/60">
			{#if preview !== null}
				<img src={preview} alt="" class="h-full w-full object-cover" />
			{:else}
				<span class="rounded-md border border-line px-2 py-1 text-[11px] font-semibold text-ink2">
					{fileExtension(attachment.filename)}
				</span>
			{/if}
		</span>
		<span class="grid gap-0.5 px-2.5 py-2 text-left">
			<span class="truncate text-[12.5px] text-ink" title={attachment.filename}>
				{attachment.filename}
			</span>
			<span class="flex items-center gap-1 text-[11px] text-ink3 tnum">
				{formatBytes(attachment.size_bytes)}
				<DownloadIcon class="ml-auto size-3 opacity-0 group-hover/file:opacity-100" />
			</span>
		</span>
	</Button>
	{#if canEdit}
		<Button
			variant="secondary"
			size="icon-sm"
			class="absolute top-1.5 right-1.5 opacity-0 group-hover/file:opacity-100 focus-visible:opacity-100"
			aria-label={`Delete ${attachment.filename}`}
			onclick={onDelete}
		>
			<Trash2Icon />
		</Button>
	{/if}
</Card.Root>
