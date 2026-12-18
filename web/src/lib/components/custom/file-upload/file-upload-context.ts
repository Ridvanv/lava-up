import { getContext, setContext } from 'svelte';

export interface FileUploadContext {
	readonly disabled: boolean;
	readonly isDragging: boolean;
	setDragging: (value: boolean) => void;
	openPicker: () => void;
	receive: (files: FileList | null) => void;
}

const KEY = Symbol('fileUpload');

export function setFileUploadContext(context: FileUploadContext): void {
	setContext(KEY, context);
}

export function getFileUploadContext(): FileUploadContext {
	const context = getContext<FileUploadContext | undefined>(KEY);

	if (context === undefined) throw new Error('FileUpload parts must be inside <FileUpload.Root>.');

	return context;
}
