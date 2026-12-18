import type { Download } from '@lavaup/sdk/rest';

/** Saves a downloaded report in the browser under the server's file name (or `fallback`). */
export function saveDownload(file: Download, fallback: string): void {
	const url = URL.createObjectURL(file.blob);
	const link = document.createElement('a');

	link.href = url;
	link.download = file.filename ?? fallback;
	link.click();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** Share of `part` in `whole`, as a 0–100 width; 0 when there is nothing. */
export function share(part: number, whole: number): number {
	return whole <= 0 ? 0 : Math.min(100, Math.round((part / whole) * 100));
}
