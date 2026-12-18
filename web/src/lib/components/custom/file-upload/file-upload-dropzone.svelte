<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';
	import { getFileUploadContext } from './file-upload-context';
	import {
		fileUploadDropzoneVariants,
		type FileUploadDropzoneVariants
	} from './file-upload-variants';

	type Props = WithElementRef<HTMLAttributes<HTMLDivElement>> & FileUploadDropzoneVariants;
	let {
		ref = $bindable(null),
		class: className,
		variant,
		size,
		children,
		...restProps
	}: Props = $props();

	const upload = getFileUploadContext();
</script>

<div
	bind:this={ref}
	data-slot="file-upload-dropzone"
	data-dragging={upload.isDragging}
	role="button"
	tabindex={upload.disabled ? -1 : 0}
	aria-disabled={upload.disabled}
	class={cn(fileUploadDropzoneVariants({ variant, size }), className)}
	onclick={upload.openPicker}
	onkeydown={(event) => {
		if (event.key === 'Enter' || event.key === ' ') {
			event.preventDefault();
			upload.openPicker();
		}
	}}
	ondragenter={(event) => {
		event.preventDefault();
		upload.setDragging(true);
	}}
	ondragover={(event) => event.preventDefault()}
	ondragleave={(event) => {
		if (
			event.currentTarget.contains(event.relatedTarget instanceof Node ? event.relatedTarget : null)
		)
			return;
		upload.setDragging(false);
	}}
	ondrop={(event) => {
		event.preventDefault();
		upload.setDragging(false);
		upload.receive(event.dataTransfer?.files ?? null);
	}}
	{...restProps}
>
	{@render children?.()}
</div>
