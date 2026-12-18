import { isRpcError, type ConnectionStatus, type LavaUpClient } from '@lavaup/sdk';
import { Awareness } from 'y-protocols/awareness';
import * as yjs from 'yjs';

export type DocChange = {
	readonly pageId: string;
	readonly update: Uint8Array;
	readonly connectionId?: string | undefined;
};

export type DocPresence = {
	readonly pageId: string;
	readonly connectionId: string;
	readonly userId: string;
	readonly userName: string;
	readonly color: string;
	readonly cursor: Uint8Array;
	readonly selection: Uint8Array;
};

export type DocAwarenessInput = Omit<DocPresence, 'userId'>;

/**
 * What the provider needs from the live connection: the LiveService doc calls and the doc events
 * of the shared `Watch` stream. `sdkTransport` adapts the SDK client; tests pass a fake.
 */
export interface LiveDocTransport {
	readonly status: ConnectionStatus;
	start(): void;
	onChange(listener: (change: DocChange) => void): () => void;
	onPresence(listener: (presence: DocPresence) => void): () => void;
	onClosed(listener: (closed: { pageId: string; reason: string }) => void): () => void;
	onResync(listener: () => void): () => void;
	onStatus(listener: (status: ConnectionStatus) => void): () => void;
	subscribe(pageId: string, connectionId: string): Promise<void>;
	sync(
		pageId: string,
		connectionId: string,
		stateVector: Uint8Array
	): Promise<{ update: Uint8Array; stateVector: Uint8Array }>;
	update(pageId: string, connectionId: string, update: Uint8Array): Promise<void>;
	awareness(input: DocAwarenessInput): Promise<void>;
	unsubscribe(pageId: string, connectionId: string): Promise<void>;
}

export function sdkTransport(live: LavaUpClient['live']): LiveDocTransport {
	const { events } = live;

	return {
		get status() {
			return events.status;
		},
		start: () => events.start(),
		onChange: (listener) => events.on('docChanged', ({ payload }) => listener(payload)),
		onPresence: (listener) => events.on('awareness', ({ payload }) => listener(payload)),
		onClosed: (listener) => events.on('docSubscriptionEnded', ({ payload }) => listener(payload)),
		onResync: (listener) => events.on('resync', () => listener()),
		onStatus: (listener) => events.onStatus(listener),
		async subscribe(pageId, connectionId) {
			await live.call('docSubscribe', { pageId, connectionId });
		},
		async sync(pageId, connectionId, stateVector) {
			const synced = await live.call('docSync', { pageId, connectionId, stateVector });

			return { update: synced.update, stateVector: synced.stateVector };
		},
		async update(pageId, connectionId, update) {
			await live.call('docUpdate', { pageId, connectionId, update });
		},
		async awareness(input) {
			await live.call('docAwareness', input);
		},
		async unsubscribe(pageId, connectionId) {
			await live.call('docUnsubscribe', { pageId, connectionId });
		}
	};
}

export type LiveIdentity = {
	readonly userId: string;
	readonly name: string;
	readonly color: string;
};

/**
 * `connecting` until the first sync; `live` while updates flow; `offline` while the stream or a
 * send is down (local edits stay in the `yjs.Doc` and go out on reconnect); `ended` once the server
 * closed this page for us (access lost, archived): read-only from then on.
 */
export type LiveStatus = 'connecting' | 'live' | 'offline' | 'ended';

export type LiveState = {
	readonly status: LiveStatus;
	/** Local changes not yet stored by the server. */
	readonly pending: boolean;
	readonly endedReason: string | null;
};

/** One other editor connection on the page (a person can have several tabs). */
export type LivePeer = {
	readonly connectionId: string;
	readonly userId: string;
	readonly name: string;
	readonly color: string;
	readonly lastSeen: number;
	readonly lastEdit: number | null;
};

/**
 * A change stored on the server: ours (`self`), or someone else's (who, when their awareness has
 * told us; a change can arrive before it).
 */
export type LiveEdit = {
	readonly self: boolean;
	readonly userId: string | null;
	readonly name: string | null;
	readonly at: number;
};

/** The Yjs root the backend validates and turns into Markdown. */
export const DOC_FIELD = 'content';

const BATCH_MS = 50;
const AWARENESS_MS = 100;
const HEARTBEAT_MS = 15_000;

/** No awareness for this long: the connection is gone (there is no leave event). */
export const PEER_TIMEOUT_MS = 30_000;
const RETRY_MS = [500, 1000, 2000, 4000, 8000];
const REMOTE = Symbol('remote');

/**
 * Connect-Yjs provider (plan 18.6): keeps a `yjs.Doc` and a y-protocols `Awareness` in step with the
 * backend over the LiveService RPCs and the shared `Watch` stream. No Svelte here.
 */
export class ConnectYjsProvider {
	readonly doc = new yjs.Doc();
	readonly awareness = new Awareness(this.doc);
	readonly connectionId: string;
	readonly #client: LiveDocTransport;
	readonly #pageId: string;
	readonly #identity: LiveIdentity;
	#state: LiveState = { status: 'connecting', pending: false, endedReason: null };
	readonly #peers = new Map<string, LivePeer & { clientId: number }>();
	readonly #stateListeners = new Set<(state: LiveState) => void>();
	readonly #peerListeners = new Set<(peers: readonly LivePeer[]) => void>();
	readonly #editListeners = new Set<(edit: LiveEdit) => void>();
	readonly #offs: (() => void)[] = [];
	#outbox: Uint8Array[] = [];
	#sending = false;
	#sendTimer: ReturnType<typeof setTimeout> | null = null;
	#failures = 0;
	#awarenessTimer: ReturnType<typeof setTimeout> | null = null;
	#heartbeat: ReturnType<typeof setInterval> | null = null;
	#sweep: ReturnType<typeof setInterval> | null = null;
	#synced = false;
	#syncing: Promise<void> | null = null;
	#destroyed = false;

	constructor(client: LiveDocTransport, pageId: string, identity: LiveIdentity) {
		this.#client = client;
		this.#pageId = pageId;
		this.#identity = identity;
		this.connectionId = crypto.randomUUID();
	}

	get state(): LiveState {
		return this.#state;
	}

	get peers(): readonly LivePeer[] {
		return [...this.#peers.values()];
	}

	onState(listener: (state: LiveState) => void): () => void {
		this.#stateListeners.add(listener);
		listener(this.#state);

		return () => this.#stateListeners.delete(listener);
	}

	onPeers(listener: (peers: readonly LivePeer[]) => void): () => void {
		this.#peerListeners.add(listener);
		listener(this.peers);

		return () => this.#peerListeners.delete(listener);
	}

	/** Every stored change, so "last updated" follows along. */
	onEdited(listener: (edit: LiveEdit) => void): () => void {
		this.#editListeners.add(listener);

		return () => this.#editListeners.delete(listener);
	}

	#edited(edit: LiveEdit): void {
		for (const listener of [...this.#editListeners]) listener(edit);
	}

	/**
	 * Subscribes and loads the stored document. Rejects when co-editing is not available for this
	 * page (feature off, no access); the caller then falls back to plain saving.
	 */
	async start(): Promise<void> {
		const events = this.#client;

		this.#offs.push(
			events.onChange((payload) => {
				if (payload.pageId !== this.#pageId || payload.connectionId === this.connectionId) return;
				yjs.applyUpdate(this.doc, payload.update, REMOTE);
				const peer =
					payload.connectionId === undefined ? undefined : this.#peers.get(payload.connectionId);

				if (peer !== undefined) {
					this.#peers.set(peer.connectionId, {
						...peer,
						lastEdit: Date.now(),
						lastSeen: Date.now()
					});
					this.#emitPeers();
				}
				this.#edited({
					self: false,
					userId: peer?.userId ?? null,
					name: peer?.name ?? null,
					at: Date.now()
				});
			}),
			events.onPresence((payload) => {
				if (payload.pageId !== this.#pageId || payload.connectionId === this.connectionId) return;
				this.#remoteAwareness(payload);
			}),
			events.onClosed((payload) => {
				if (payload.pageId === this.#pageId) this.#end(payload.reason);
			}),
			events.onResync(() => void this.#resync()),
			events.onStatus((status) => {
				if (this.#ended()) return;
				if (status === 'open') void this.#resync();
				else if (status === 'reconnecting' || status === 'closed')
					this.#setState({ status: 'offline' });
			})
		);
		events.start();

		await this.#client.subscribe(this.#pageId, this.connectionId);
		await this.#sync();
		this.#synced = true;

		const onUpdate = (update: Uint8Array, origin: unknown): void => {
			if (origin === REMOTE || this.#ended()) return;
			this.#outbox.push(update);
			this.#setState({ pending: true });
			this.#scheduleSend(BATCH_MS);
		};
		const onAwareness = (
			{ updated, added }: { updated: number[]; added: number[] },
			origin: unknown
		): void => {
			if (origin === REMOTE) return;
			if ([...updated, ...added].includes(this.doc.clientID)) this.#scheduleAwareness();
		};

		this.doc.on('update', onUpdate);
		this.awareness.on('change', onAwareness);
		this.#offs.push(
			() => this.doc.off('update', onUpdate),
			() => this.awareness.off('change', onAwareness)
		);
		this.#heartbeat = setInterval(() => void this.#sendAwareness(), HEARTBEAT_MS);
		this.#sweep = setInterval(() => this.#expirePeers(), 3000);
		this.#setState({
			status: events.status === 'reconnecting' || events.status === 'closed' ? 'offline' : 'live'
		});
		void this.#sendAwareness();
	}

	/** Sends what is left, then closes the subscription. */
	async destroy(): Promise<void> {
		if (this.#destroyed) return;
		this.#destroyed = true;
		for (const off of this.#offs.splice(0)) off();
		for (const timer of [this.#sendTimer, this.#awarenessTimer])
			if (timer !== null) clearTimeout(timer);
		if (this.#heartbeat !== null) clearInterval(this.#heartbeat);
		if (this.#sweep !== null) clearInterval(this.#sweep);
		if (this.#synced && !this.#ended()) {
			await this.#flush().catch(() => undefined);
			await this.#client.unsubscribe(this.#pageId, this.connectionId).catch(() => undefined);
		}
		this.awareness.destroy();
		this.doc.destroy();
	}

	/** Best effort on tab close: no awaiting, the page is going away. */
	leave(): void {
		if (!this.#synced || this.#ended()) return;
		void this.#flush().catch(() => undefined);
		void this.#client.unsubscribe(this.#pageId, this.connectionId).catch(() => undefined);
	}

	/** Catches up with the server, then sends whatever the server lacks (edits made offline). */
	async #sync(): Promise<void> {
		const synced = await this.#client.sync(
			this.#pageId,
			this.connectionId,
			yjs.encodeStateVector(this.doc)
		);

		if (synced.update.length > 0) yjs.applyUpdate(this.doc, synced.update, REMOTE);
		if (!this.#synced) return;
		const missing = yjs.encodeStateAsUpdate(this.doc, synced.stateVector);

		// An update that carries nothing is two zero bytes (no structs, empty delete set).
		if (missing.length > 2) {
			this.#outbox = [missing];
			this.#setState({ pending: true });
			this.#scheduleSend(0);
		}
	}

	#resync(): Promise<void> {
		if (!this.#synced || this.#destroyed || this.#ended()) return Promise.resolve();
		this.#syncing ??= this.#sync()
			.then(() => {
				this.#setState({ status: 'live' });
				void this.#sendAwareness();
			})
			.catch((problem: unknown) => this.#failed(problem))
			.finally(() => (this.#syncing = null));

		return this.#syncing;
	}

	#scheduleSend(delay: number): void {
		if (this.#sendTimer !== null || this.#sending) return;
		this.#sendTimer = setTimeout(() => {
			this.#sendTimer = null;
			void this.#flush().catch(() => undefined);
		}, delay);
	}

	async #flush(): Promise<void> {
		if (this.#sending || this.#outbox.length === 0 || this.#ended()) return;
		this.#sending = true;
		const batch = this.#outbox;
		const update = batch.length === 1 ? batch[0] : yjs.mergeUpdates(batch);

		this.#outbox = [];
		try {
			if (update !== undefined) {
				await this.#client.update(this.#pageId, this.connectionId, update);
				this.#edited({
					self: true,
					userId: this.#identity.userId,
					name: this.#identity.name,
					at: Date.now()
				});
			}
			this.#failures = 0;
			if (this.#state.status === 'offline' && this.#client.status === 'open')
				this.#setState({ status: 'live' });
		} catch (problem) {
			// Keep it: Yjs updates are idempotent, so resending after a lost reply is safe.
			if (update !== undefined) this.#outbox.unshift(update);
			this.#failed(problem);
		} finally {
			this.#sending = false;
		}
		this.#setState({ pending: this.#outbox.length > 0 });
		if (this.#outbox.length > 0 && !this.#ended()) {
			const delay =
				this.#failures === 0
					? BATCH_MS
					: (RETRY_MS[Math.min(this.#failures, RETRY_MS.length) - 1] ?? 8000);

			this.#scheduleSend(delay);
		}
	}

	#failed(problem: unknown): void {
		// The page is closed to us; or the server keeps refusing this change (a bad update, not
		// just the per-second limit, which clears within a second).
		if (
			isRpcError(problem, 'permission_denied') ||
			isRpcError(problem, 'not_found') ||
			(isRpcError(problem, 'invalid_argument') && this.#failures >= RETRY_MS.length)
		) {
			this.#end(isRpcError(problem, 'invalid_argument') ? 'rejected' : 'access');

			return;
		}
		this.#failures += 1;
		this.#setState({ status: 'offline' });
	}

	#scheduleAwareness(): void {
		if (this.#awarenessTimer !== null) return;
		this.#awarenessTimer = setTimeout(() => {
			this.#awarenessTimer = null;
			void this.#sendAwareness();
		}, AWARENESS_MS);
	}

	async #sendAwareness(): Promise<void> {
		if (!this.#synced || this.#destroyed || this.#ended()) return;
		const cursor = caretOf(this.awareness.getLocalState()?.cursor);

		try {
			await this.#client.awareness({
				pageId: this.#pageId,
				connectionId: this.connectionId,
				cursor: cursor === null ? new Uint8Array() : encodePosition(cursor.anchor),
				selection: cursor === null ? new Uint8Array() : encodePosition(cursor.head),
				userName: this.#identity.name,
				color: this.#identity.color
			});
		} catch {
			// Ephemeral: the next change or heartbeat sends it again.
		}
	}

	#remoteAwareness(payload: DocPresence): void {
		const known = this.#peers.get(payload.connectionId);
		const clientId = known?.clientId ?? clientIdOf(payload.connectionId, this.doc.clientID);
		const color = /^#[0-9a-f]{6}$/i.test(payload.color) ? payload.color : colorOf(payload.userId);
		const cursor =
			payload.cursor.length === 0
				? null
				: {
						anchor: decodePosition(payload.cursor),
						head: decodePosition(payload.selection.length > 0 ? payload.selection : payload.cursor)
					};

		this.#peers.set(payload.connectionId, {
			connectionId: payload.connectionId,
			clientId,
			userId: payload.userId,
			name: payload.userName,
			color,
			lastSeen: Date.now(),
			lastEdit: known?.lastEdit ?? null
		});
		this.awareness.states.set(clientId, { user: { name: payload.userName, color }, cursor });
		this.awareness.meta.set(clientId, {
			clock: (this.awareness.meta.get(clientId)?.clock ?? 0) + 1,
			lastUpdated: Date.now()
		});
		const change = {
			added: known === undefined ? [clientId] : [],
			updated: known === undefined ? [] : [clientId],
			removed: []
		};

		this.awareness.emit('change', [change, REMOTE]);
		this.awareness.emit('update', [change, REMOTE]);
		this.#emitPeers();
	}

	#expirePeers(): void {
		const now = Date.now();
		const removed: number[] = [];

		for (const peer of this.#peers.values())
			if (now - peer.lastSeen > PEER_TIMEOUT_MS) {
				this.#peers.delete(peer.connectionId);
				this.awareness.states.delete(peer.clientId);
				this.awareness.meta.delete(peer.clientId);
				removed.push(peer.clientId);
			}
		if (removed.length === 0) return;
		const change = { added: [], updated: [], removed };

		this.awareness.emit('change', [change, REMOTE]);
		this.awareness.emit('update', [change, REMOTE]);
		this.#emitPeers();
	}

	#ended(): boolean {
		return this.#state.status === 'ended';
	}

	#end(reason: string): void {
		if (this.#ended()) return;
		this.#outbox = [];
		this.#setState({ status: 'ended', pending: false, endedReason: reason });
	}

	#setState(next: Partial<LiveState>): void {
		const merged = { ...this.#state, ...next };

		if (
			merged.status === this.#state.status &&
			merged.pending === this.#state.pending &&
			merged.endedReason === this.#state.endedReason
		)
			return;
		this.#state = merged;
		for (const listener of [...this.#stateListeners]) listener(merged);
	}

	#emitPeers(): void {
		const peers = this.peers;

		for (const listener of [...this.#peerListeners]) listener(peers);
	}
}

/** The local caret y-tiptap keeps in awareness: relative positions as JSON, or none. */
function caretOf(value: unknown): { anchor: unknown; head: unknown } | null {
	return typeof value === 'object' && value !== null && 'anchor' in value && 'head' in value
		? { anchor: value.anchor, head: value.head }
		: null;
}

function encodePosition(json: unknown): Uint8Array {
	try {
		return yjs.encodeRelativePosition(yjs.createRelativePositionFromJSON(json));
	} catch {
		return new Uint8Array();
	}
}

function decodePosition(bytes: Uint8Array): unknown {
	return yjs.relativePositionToJSON(yjs.decodeRelativePosition(bytes));
}

/** A stable numeric awareness id per remote connection, never our own doc's id. */
function clientIdOf(connectionId: string, own: number): number {
	let hash = 2166136261;

	for (const char of connectionId) hash = Math.imul(hash ^ char.charCodeAt(0), 16777619) >>> 0;

	return hash === own ? hash + 1 : hash;
}

/** Eight colours from the theme tokens; the same person gets the same one on every screen. */
export const PRESENCE_COLORS = [
	'#9a7bff',
	'#39c98a',
	'#f5a64a',
	'#f16d79',
	'#5795f5',
	'#e66fd0',
	'#2fc4c4',
	'#d9c34a'
] as const;

export function colorOf(userId: string): string {
	let hash = 0;

	for (const char of userId) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;

	return PRESENCE_COLORS[hash % PRESENCE_COLORS.length] ?? '#9a7bff';
}
