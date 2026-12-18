import type { LavaUpClient } from '@lavaup/sdk';
import type { PresenceResponse, SetStatusRequest } from '@lavaup/sdk/rest';
import { getContext, setContext } from 'svelte';
import { SvelteMap } from 'svelte/reactivity';

type Api = LavaUpClient['api'];

export type PersonPresence = PresenceResponse;

const HEARTBEAT_MS = 60_000;
const KEY = Symbol('presence');

/**
 * Who is online and everyone's status, for avatars, chat and profiles. One per app shell: it tells
 * the server we are here every minute (online = seen in the last two minutes) and refreshes the list.
 */
export class PresenceCenter {
	readonly people = new SvelteMap<string, PersonPresence>();
	#api: Api;
	#timer: ReturnType<typeof setInterval> | undefined;

	constructor(api: Api) {
		this.#api = api;
	}

	get(userId: string): PersonPresence | null {
		return this.people.get(userId) ?? null;
	}

	start(): () => void {
		const tick = () => {
			if (document.visibilityState === 'visible') void this.#beat();
		};
		const onVisible = () => {
			if (document.visibilityState === 'visible') void this.#beat();
		};

		void this.#beat();
		this.#timer = setInterval(tick, HEARTBEAT_MS);
		document.addEventListener('visibilitychange', onVisible);

		return () => {
			clearInterval(this.#timer);
			document.removeEventListener('visibilitychange', onVisible);
		};
	}

	async refresh(): Promise<void> {
		const list = await this.#api.people.presence().catch(() => null);

		if (list === null) return;
		const seen = list.map((person) => person.user_id);

		for (const person of list) this.people.set(person.user_id, person);
		for (const id of [...this.people.keys()]) if (!seen.includes(id)) this.people.delete(id);
	}

	async setStatus(body: SetStatusRequest): Promise<void> {
		const mine = await this.#api.people.setStatus(body);

		this.people.set(mine.user_id, mine);
	}

	async clearStatus(userId: string): Promise<void> {
		await this.#api.people.clearStatus();
		const current = this.people.get(userId);

		if (current !== undefined) this.people.set(userId, { ...current, status: null });
	}

	async #beat(): Promise<void> {
		const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

		await this.#api.people.heartbeat({ time_zone: timeZone }).catch(() => undefined);
		await this.refresh();
	}
}

export function setPresence(center: PresenceCenter): PresenceCenter {
	return setContext(KEY, center);
}

/** `null` outside the app shell (public pages): avatars there show no presence. */
export function getPresence(): PresenceCenter | null {
	return getContext<PresenceCenter | undefined>(KEY) ?? null;
}
