export type AccessList = {
	readonly id: string;
	readonly name: string;
	readonly key: string;
	readonly spaceId: string;
	readonly spaceName: string;
};

/** Lists grouped by space, in the order they arrive (the sidebar's order). */
export function bySpace(
	lists: readonly AccessList[]
): { spaceId: string; spaceName: string; lists: AccessList[] }[] {
	const groups: { spaceId: string; spaceName: string; lists: AccessList[] }[] = [];

	for (const list of lists) {
		const group = groups.find((item) => item.spaceId === list.spaceId);

		if (group === undefined)
			groups.push({ spaceId: list.spaceId, spaceName: list.spaceName, lists: [list] });
		else group.lists.push(list);
	}

	return groups;
}

/** A copy of `access` with the team added to or removed from one list. */
export function toggleAccess(
	access: Readonly<Record<string, readonly string[]>>,
	listId: string,
	teamId: string,
	on: boolean
): Record<string, string[]> {
	const next = Object.fromEntries(Object.entries(access).map(([key, ids]) => [key, [...ids]]));
	const current = next[listId] ?? [];

	next[listId] = on
		? current.includes(teamId)
			? current
			: [...current, teamId]
		: current.filter((id) => id !== teamId);

	return next;
}
