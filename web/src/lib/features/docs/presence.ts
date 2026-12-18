import { PEER_TIMEOUT_MS, type LivePeer } from './connect-yjs-provider';

/** Someone on the page: one entry per person, however many tabs they have open. */
export type PresentPerson = {
	readonly userId: string;
	readonly name: string;
	readonly color: string;
	/** Typed in the last 30 s, on any of their tabs. */
	readonly editing: boolean;
};

/**
 * The people with this page open, besides the current user: deduplicated per person, editors
 * first, then by name. A connection silent for 30 s has left.
 */
export function presentPeople(
	peers: readonly LivePeer[],
	selfUserId: string,
	now: number
): PresentPerson[] {
	const people = new Map<string, PresentPerson>();

	for (const peer of peers) {
		if (peer.userId === selfUserId || now - peer.lastSeen > PEER_TIMEOUT_MS) continue;
		const editing = peer.lastEdit !== null && now - peer.lastEdit <= PEER_TIMEOUT_MS;
		const known = people.get(peer.userId);

		people.set(peer.userId, {
			userId: peer.userId,
			name: known?.name ?? peer.name,
			color: known?.color ?? peer.color,
			editing: editing || (known?.editing ?? false)
		});
	}

	return [...people.values()].sort(
		(left, right) =>
			Number(right.editing) - Number(left.editing) || left.name.localeCompare(right.name)
	);
}
