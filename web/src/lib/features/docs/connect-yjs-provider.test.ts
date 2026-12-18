import type { ConnectionStatus } from '@lavaup/sdk';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as yjs from 'yjs';
import {
	ConnectYjsProvider,
	DOC_FIELD,
	type DocAwarenessInput,
	type DocChange,
	type DocPresence,
	type LiveDocTransport,
	type LivePeer
} from './connect-yjs-provider';
import { presentPeople } from './presence';

/** A stand-in for the backend: one stored Yjs document, fanned out to every other connection. */
class FakeServer {
	readonly doc = new yjs.Doc();
	readonly clients: FakeTransport[] = [];
	failUpdates = 0;

	connect(): FakeTransport {
		const client = new FakeTransport(this);

		this.clients.push(client);

		return client;
	}
}

class FakeTransport implements LiveDocTransport {
	status: ConnectionStatus = 'open';
	readonly sent: string[] = [];
	readonly changes = new Set<(change: DocChange) => void>();
	readonly presences = new Set<(presence: DocPresence) => void>();
	readonly closes = new Set<(closed: { pageId: string; reason: string }) => void>();
	readonly statuses = new Set<(status: ConnectionStatus) => void>();
	readonly #server: FakeServer;

	constructor(server: FakeServer) {
		this.#server = server;
	}

	start(): void {}

	onChange(listener: (change: DocChange) => void): () => void {
		this.changes.add(listener);

		return () => this.changes.delete(listener);
	}

	onPresence(listener: (presence: DocPresence) => void): () => void {
		this.presences.add(listener);

		return () => this.presences.delete(listener);
	}

	onClosed(listener: (closed: { pageId: string; reason: string }) => void): () => void {
		this.closes.add(listener);

		return () => this.closes.delete(listener);
	}

	onResync(): () => void {
		return () => undefined;
	}

	onStatus(listener: (status: ConnectionStatus) => void): () => void {
		this.statuses.add(listener);

		return () => this.statuses.delete(listener);
	}

	subscribe(): Promise<void> {
		this.sent.push('subscribe');

		return Promise.resolve();
	}

	sync(
		_pageId: string,
		_connectionId: string,
		stateVector: Uint8Array
	): Promise<{ update: Uint8Array; stateVector: Uint8Array }> {
		this.sent.push('sync');

		return Promise.resolve({
			update: yjs.encodeStateAsUpdate(this.#server.doc, stateVector),
			stateVector: yjs.encodeStateVector(this.#server.doc)
		});
	}

	update(pageId: string, connectionId: string, update: Uint8Array): Promise<void> {
		this.sent.push('update');
		if (this.#server.failUpdates > 0) {
			this.#server.failUpdates -= 1;

			return Promise.reject(new Error('network'));
		}
		yjs.applyUpdate(this.#server.doc, update);
		for (const client of this.#server.clients)
			for (const listener of client.changes) listener({ pageId, update, connectionId });

		return Promise.resolve();
	}

	awareness(input: DocAwarenessInput): Promise<void> {
		for (const client of this.#server.clients)
			for (const listener of client.presences)
				listener({ ...input, userId: `user-${input.userName}` });

		return Promise.resolve();
	}

	unsubscribe(): Promise<void> {
		this.sent.push('unsubscribe');

		return Promise.resolve();
	}

	setStatus(status: ConnectionStatus): void {
		this.status = status;
		for (const listener of this.statuses) listener(status);
	}
}

function firstText(doc: yjs.Doc): yjs.XmlText {
	const paragraph = doc.getXmlFragment(DOC_FIELD).get(0);
	const text = paragraph instanceof yjs.XmlElement ? paragraph.get(0) : null;

	if (!(text instanceof yjs.XmlText)) throw new Error('no paragraph text');

	return text;
}

function seed(server: FakeServer, value: string): void {
	const paragraph = new yjs.XmlElement('paragraph');

	paragraph.insert(0, [new yjs.XmlText(value)]);
	server.doc.getXmlFragment(DOC_FIELD).insert(0, [paragraph]);
}

const content = (doc: yjs.Doc): string => doc.getXmlFragment(DOC_FIELD).toJSON();
const person = (id: string, name: string) => ({ userId: id, name, color: '#39c98a' });

const settle = async (): Promise<void> => {
	await vi.advanceTimersByTimeAsync(200);
};

describe('ConnectYjsProvider', () => {
	afterEach(() => {
		vi.useRealTimers();
	});

	it('loads the stored page, then shares edits both ways, ignoring its own echo', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();

		seed(server, 'Hello');
		const ann = new ConnectYjsProvider(server.connect(), 'page', person('a', 'Ann'));
		const bo = new ConnectYjsProvider(server.connect(), 'page', person('b', 'Bo'));

		await ann.start();
		await bo.start();
		expect(content(ann.doc)).toContain('Hello');
		expect(ann.state.status).toBe('live');

		firstText(ann.doc).insert(0, 'Hi! ');
		firstText(bo.doc).insert(0, '>> ');
		await settle();

		expect(content(ann.doc)).toBe(content(bo.doc));
		expect(content(ann.doc)).toContain('Hi! ');
		expect(content(bo.doc)).toContain('>> ');
		expect(content(server.doc)).toBe(content(ann.doc));
		expect(ann.state.pending).toBe(false);
	});

	it('batches quick typing into one update', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();

		seed(server, '');
		const transport = server.connect();
		const provider = new ConnectYjsProvider(transport, 'page', person('a', 'Ann'));

		await provider.start();
		for (const char of 'abcde') firstText(provider.doc).insert(0, char);
		await settle();

		expect(transport.sent.filter((method) => method === 'update')).toHaveLength(1);
	});

	it('keeps edits through a failed send and sends them again', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();

		seed(server, '');
		const provider = new ConnectYjsProvider(server.connect(), 'page', person('a', 'Ann'));

		await provider.start();
		server.failUpdates = 1;
		firstText(provider.doc).insert(0, 'kept');
		await settle();
		expect(provider.state).toMatchObject({ status: 'offline', pending: true });

		await vi.advanceTimersByTimeAsync(1000);
		expect(content(server.doc)).toContain('kept');
		expect(provider.state).toMatchObject({ status: 'live', pending: false });
	});

	it('catches up after a reconnect with what it missed', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();

		seed(server, 'x');
		const transport = server.connect();
		const provider = new ConnectYjsProvider(transport, 'page', person('a', 'Ann'));

		await provider.start();
		transport.setStatus('reconnecting');
		expect(provider.state.status).toBe('offline');
		// Someone typed while this tab was offline: the event never reached it.
		firstText(server.doc).insert(0, 'missed ');
		transport.setStatus('open');
		await settle();

		expect(content(provider.doc)).toContain('missed ');
		expect(provider.state.status).toBe('live');
	});

	it('turns read-only when the server ends the subscription', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();
		const transport = server.connect();
		const provider = new ConnectYjsProvider(transport, 'page', person('a', 'Ann'));

		await provider.start();
		for (const listener of transport.closes) listener({ pageId: 'page', reason: 'page_archived' });

		expect(provider.state).toMatchObject({ status: 'ended', endedReason: 'page_archived' });
	});

	it('shows who else is here, and drops them after 30 s of silence', async () => {
		vi.useFakeTimers();
		const server = new FakeServer();

		seed(server, 'Hello');
		const ann = new ConnectYjsProvider(server.connect(), 'page', person('a', 'Ann'));
		const bo = new ConnectYjsProvider(server.connect(), 'page', person('b', 'Bo'));
		let peers: readonly LivePeer[] = [];

		ann.onPeers((list) => (peers = list));
		await ann.start();
		await bo.start();
		await settle();

		expect(peers.map((peer) => peer.name)).toEqual(['Bo']);
		expect(
			[...ann.awareness.getStates().values()].some((state) => JSON.stringify(state).includes('Bo'))
		).toBe(true);

		await bo.destroy();
		await vi.advanceTimersByTimeAsync(34_000);
		expect(peers).toEqual([]);
	});
});

describe('presentPeople', () => {
	const peer = (connectionId: string, userId: string, lastEdit: number | null): LivePeer => ({
		connectionId,
		userId,
		name: userId === 'b' ? 'Bo' : 'Cy',
		color: '#fff',
		lastSeen: 1000,
		lastEdit
	});

	it('lists each person once, editors first, never yourself', () => {
		const people = presentPeople(
			[peer('1', 'c', null), peer('2', 'b', null), peer('3', 'b', 900), peer('4', 'a', 950)],
			'a',
			1000
		);

		expect(people).toEqual([
			{ userId: 'b', name: 'Bo', color: '#fff', editing: true },
			{ userId: 'c', name: 'Cy', color: '#fff', editing: false }
		]);
	});

	it('forgets connections silent for 30 s', () => {
		expect(presentPeople([peer('1', 'b', null)], 'a', 1000 + 31_000)).toEqual([]);
	});
});
