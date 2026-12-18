import { resolve } from '$app/paths';

/** The space's Docs page: the space's own docs and its folders'. */
export function docsHref(spaceId: string): string {
	return resolve('/(protected)/spaces/[spaceId]/docs', { spaceId });
}

/** A project's (list's) Docs page: its docs and each sprint's; `sprint` opens it on one sprint. */
export function projectDocsHref(
	spaceId: string,
	listId: string,
	sprintId: string | null = null
): string {
	const base = resolve('/(protected)/spaces/[spaceId]/lists/[listId]/docs', { spaceId, listId });

	return sprintId === null ? base : `${base}?sprint=${encodeURIComponent(sprintId)}`;
}

/** A doc, open on one of its pages (its first page without one). */
export function docHref(spaceId: string, docId: string, pageId: string | null = null): string {
	const base = resolve('/(protected)/spaces/[spaceId]/docs/[docId]', { spaceId, docId });

	return pageId === null ? base : `${base}?page=${encodeURIComponent(pageId)}`;
}

/** The space's Docs page, filtered to one folder's docs. */
export function folderDocsHref(spaceId: string, folderId: string): string {
	const base = resolve('/(protected)/spaces/[spaceId]/docs', { spaceId });

	return `${base}?folder=${encodeURIComponent(folderId)}`;
}
