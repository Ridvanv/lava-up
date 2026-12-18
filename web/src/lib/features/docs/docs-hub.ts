/**
 * Docs pages (ClickUp's Docs): a space's page holds the space's own docs and its folders' docs; each
 * project (list) has its own page with its docs and a section per sprint.
 */
export type HubFolder = { readonly id: string; readonly name: string };

export type HubDoc = {
	readonly group_id: string | null;
	readonly sprint_id: string | null;
	readonly folder_id: string | null;
};

export type HubSection =
	| { readonly kind: 'space'; readonly id: null; readonly name: string }
	| { readonly kind: 'folder'; readonly id: string; readonly name: string };

/** `all`, `space` (the space's own docs) or a folder id. */
export type HubFilter = string;

/** The space's page: the space's own docs first, then each folder's. */
export function spaceSections(spaceName: string, folders: readonly HubFolder[]): HubSection[] {
	return [
		{ kind: 'space', id: null, name: spaceName },
		...folders.map((folder): HubSection => ({ kind: 'folder', id: folder.id, name: folder.name }))
	];
}

export function visibleSections(sections: readonly HubSection[], filter: HubFilter): HubSection[] {
	if (filter === 'all') return [...sections];
	if (filter === 'space') return sections.filter((section) => section.kind === 'space');

	return sections.filter((section) => section.id === filter);
}

/** Whether a doc belongs on the space's page in this section (project docs have their own page). */
export function inSection(doc: HubDoc, section: HubSection): boolean {
	return section.kind === 'space'
		? doc.group_id === null && doc.folder_id === null
		: doc.folder_id === section.id;
}

/** A project's docs: its own (`sprintId` null) or one sprint's. */
export function projectDocs<Doc extends HubDoc>(
	docs: readonly Doc[],
	listId: string,
	sprintId: string | null
): Doc[] {
	return docs.filter((doc) => doc.group_id === listId && doc.sprint_id === sprintId);
}
