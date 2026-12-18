import type { ListNode, SpaceNode, SprintNode } from '#lib/features/sprints/space-tree.js';

const includes = (text: string, query: string) => text.toLowerCase().includes(query);

function filterList(list: ListNode, query: string): ListNode | null {
	if (includes(list.name, query)) return list;
	const sprints = list.sprints.filter((sprint) => includes(sprint.name, query));

	return sprints.length > 0 ? { ...list, sprints } : null;
}

/** "Filter spaces & lists": keeps a branch when its space, folder, list or a sprint matches. */
export function filterSpaces(spaces: readonly SpaceNode[], raw: string): SpaceNode[] {
	const query = raw.trim().toLowerCase();

	if (query === '') return [...spaces];

	return spaces.flatMap((space) => {
		if (includes(space.name, query)) return [space];
		const lists = space.lists.flatMap((list) => filterList(list, query) ?? []);
		const folders = space.folders.flatMap((folder) => {
			if (includes(folder.name, query)) return [folder];
			const kept = folder.lists.flatMap((list) => filterList(list, query) ?? []);

			return kept.length > 0 ? [{ ...folder, lists: kept }] : [];
		});

		return lists.length > 0 || folders.length > 0 ? [{ ...space, lists, folders }] : [];
	});
}

export function allLists(spaces: readonly SpaceNode[]): ListNode[] {
	return spaces.flatMap((space) => [
		...space.lists,
		...space.folders.flatMap((folder) => folder.lists)
	]);
}

export function favoriteSprints(
	spaces: readonly SpaceNode[],
	ids: readonly string[]
): SprintNode[] {
	const sprints = allLists(spaces).flatMap((list) => list.sprints);

	return ids.flatMap((id) => sprints.find((sprint) => sprint.id === id) ?? []);
}
