<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';
	import { sortFiles, type FileRejection } from './file-upload-accept';
	import { setFileUploadContext } from './file-upload-context';

	type Props = WithElementRef<HTMLAttributes<HTMLDivElement>> & {
		/** e.g. "image/*,application/pdf"; omitted = any (the backend decides). */
		accept?: string;
		multiple?: boolean;
		/** A UX pre-check only; the backend's 413 stays authoritative. */
		maxSizeBytes?: number | null;
		maxFiles?: number;
		disabled?: boolean;
		onFilesSelected: (files: File[]) => void;
		onFilesRejected?: (rejections: FileRejection[]) => void;
	};
	let {
		ref = $bindable(null),
		class: className,
		accept,
		multiple = true,
		maxSizeBytes = null,
		maxFiles = 20,
		disabled = false,
		onFilesSelected,
		onFilesRejected,
		children,
		...restProps
	}: Props = $props();

	let input = $state<HTMLInputElement | null>(null);
	let isDragging = $state(false);

	function receive(list: FileList | null): void {
		if (disabled || list === null) return;
		const { accepted, rejected } = sortFiles(list, { accept, maxSizeBytes, maxFiles });

		if (accepted.length > 0) onFilesSelected(accepted);
		if (rejected.length > 0) onFilesRejected?.(rejected);
		if (input !== null) input.value = ''; // the same file can be picked again
	}

	setFileUploadContext({
		get disabled() {
			return disabled;
		},
		get isDragging() {
			return isDragging;
		},
		setDragging: (value: boolean) => (isDragging = value),
		openPicker: () => {
			if (!disabled) input?.click();
		},
		receive
	});
</script>

<div
	bind:this={ref}
	data-slot="file-upload"
	class={cn('relative flex flex-col gap-2', className)}
	{...restProps}
>
	<input
		bind:this={input}
		type="file"
		class="sr-only"
		tabindex="-1"
		aria-hidden="true"
		{accept}
		{multiple}
		{disabled}
		onchange={(event) => receive(event.currentTarget.files)}
	/>
	{@render children?.()}
</div>
