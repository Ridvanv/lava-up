import { getContext, setContext } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';
import type { LavaUpClient } from '@lavaup/sdk';
import type { ChannelResponse } from '@lavaup/sdk/rest';

type Client = Pick<LavaUpClient, 'api' | 'live'>;

const REFRESH_DEBOUNCE_MS = 200;

/** How long a "typing" hint shows without a new one. */
export const TYPING_TTL_MS = 4000;

type MessageListener = (channelId: string, messageId: string) => void;

/**
 * Chat for the whole shell: the channel list with unread counts (sidebar badge) and who is typing.
 * REST is the source of truth; a live `chatMessage` hint re-reads the channel list and tells the
 * open conversation to re-read its messages. `chatTyping` hints are never stored.
 */
export class ChatCenter {
	channels = $state<ChannelResponse[]>([]);
	loaded = $state(false);
	/** channel id → user id → when the hint expires (ms). */
	readonly typing = new SvelteMap<string, SvelteMap<string, number>>();
	readonly #client: Client;
	#listeners: readonly MessageListener[] = [];
	#cleanup: (() => void)[] = [];
	#timer: ReturnType<typeof setTimeout> | undefined;
	#wasOpen = false;

	constructor(client: Client) {
		this.#client = client;
	}

	get unread(): number {
		return this.channels.reduce((total, channel) => total + channel.unread_count, 0);
	}

	start(): void {
		const events = this.#client.live.events;

		this.#cleanup = [
			events.on('chatMessage', (event) => {
				for (const listener of this.#listeners) {
					listener(event.payload.channelId, event.payload.messageId);
				}
				this.#clearTyping(event.payload.channelId);
				this.#schedule();
			}),
			events.on('chatTyping', (event) => {
				this.#typed(event.payload.channelId, event.payload.userId);
			}),
			events.on('resync', () => this.#schedule()),
			events.onStatus((status) => {
				if (status === 'open' && this.#wasOpen) this.#schedule();
				if (status === 'open') this.#wasOpen = true;
			})
		];
		events.start();
		void this.refresh();
	}

	stop(): void {
		clearTimeout(this.#timer);
		for (const off of this.#cleanup) off();
		this.#cleanup = [];
	}

	/** Calls `listener` for every live message change; returns the unsubscribe. */
	onMessage(listener: MessageListener): () => void {
		this.#listeners = [...this.#listeners, listener];

		return () => {
			this.#listeners = this.#listeners.filter((item) => item !== listener);
		};
	}

	async refresh(): Promise<void> {
		try {
			this.channels = await this.#client.api.chat.channels();
		} catch {
			// Keep what we have; the next hint or reconnect tries again.
		} finally {
			this.loaded = true;
		}
	}

	/** Marks a channel read here at once; the server is told by the caller. */
	markRead(channelId: string): void {
		this.channels = this.channels.map((channel) =>
			channel.id === channelId ? { ...channel, unread_count: 0, joined: true } : channel
		);
	}

	/** Who is typing in a channel right now, oldest hint first. */
	typingIn(channelId: string, now: number): string[] {
		const users = this.typing.get(channelId);

		if (users === undefined) return [];

		return [...users.entries()].filter(([, until]) => until > now).map(([userId]) => userId);
	}

	#typed(channelId: string, userId: string): void {
		const users = this.typing.get(channelId) ?? new SvelteMap<string, number>();

		users.set(userId, Date.now() + TYPING_TTL_MS);
		this.typing.set(channelId, users);
	}

	#clearTyping(channelId: string): void {
		this.typing.delete(channelId);
	}

	#schedule(): void {
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => void this.refresh(), REFRESH_DEBOUNCE_MS);
	}
}

const KEY = Symbol('chatCenter');

export function setChatCenter(center: ChatCenter): ChatCenter {
	return setContext(KEY, center);
}

export function getChatCenter(): ChatCenter {
	const center = getContext<ChatCenter | undefined>(KEY);

	if (center === undefined) throw new Error('ChatCenter is missing; AppShell sets it.');

	return center;
}
