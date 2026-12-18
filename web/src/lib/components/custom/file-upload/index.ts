/**
 * FileUpload — pick or drop files; one request per file is the caller's job (plan 10.1).
 *
 * Parts: `Root` (hidden input, checks, context), `Dropzone` (click, Enter/Space or drop).
 * Dropzone variants: `variant` default | ghost, `size` sm | default | lg.
 *
 * <FileUpload.Root onFilesSelected={upload}>
 *   <FileUpload.Dropzone>Drop files here or browse</FileUpload.Dropzone>
 * </FileUpload.Root>
 */
import Dropzone from './file-upload-dropzone.svelte';
import Root from './file-upload.svelte';

export { Root, Dropzone, Root as FileUpload, Dropzone as FileUploadDropzone };

export { accepts, sortFiles, type FileRejection } from './file-upload-accept';

export {
	fileUploadDropzoneVariants,
	type FileUploadDropzoneVariants
} from './file-upload-variants';
