import type { EmojiResponse } from '@lavaup/sdk/rest';
import { getAppProvider } from '#lib/providers/app/app-provider.js';
import { keyOfId } from './emoji-text';

const RECENT_KEY = 'lavaup:chat:recent-emoji';
const RECENT_MAX = 24;

/** Where the backend serves one emoji as a Fluent 3D image. */
export function emojiSrc(id: string): string {
	return `/api/v1/chat/emojis/${encodeURIComponent(id)}`;
}

/** The Fluent emoji catalog, loaded once per page and shared by every composer and message. */
class EmojiCatalog {
	groups = $state<string[]>([]);
	emojis = $state<EmojiResponse[]>([]);
	/** Lookup key (code points without U+FE0F) → catalog id. */
	ids = $state<ReadonlyMap<string, string>>(new Map());
	recent = $state<string[]>([]);
	#loading: Promise<void> | null = null;

	readonly byId = $derived(new Map(this.emojis.map((emoji) => [emoji.id, emoji])));

	load(fetchCatalog: () => Promise<{ groups: string[]; emojis: EmojiResponse[] }>): void {
		if (this.#loading !== null) return;
		this.#loading = fetchCatalog()
			.then((catalog) => {
				this.groups = catalog.groups;
				this.emojis = catalog.emojis;
				this.ids = new Map(catalog.emojis.map((emoji) => [keyOfId(emoji.id), emoji.id]));
				this.recent = readRecent().filter((id) => this.byId.has(id));
			})
			.catch(() => {
				// Plain Unicode still shows; try again next time a picker opens.
				this.#loading = null;
			});
	}

	remember(id: string): void {
		this.recent = [id, ...this.recent.filter((other) => other !== id)].slice(0, RECENT_MAX);
		try {
			localStorage.setItem(RECENT_KEY, JSON.stringify(this.recent));
		} catch {
			// Private mode or storage full: recents just are not kept.
		}
	}
}

function readRecent(): string[] {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]');

		return Array.isArray(raw) ? raw.filter((item): item is string => typeof item === 'string') : [];
	} catch {
		return [];
	}
}

const catalog = new EmojiCatalog();

/** The shared catalog; starts loading it on first use (call during component init). */
export function useEmojiCatalog(): EmojiCatalog {
	if (typeof window !== 'undefined') {
		const api = getAppProvider().api;

		catalog.load(() => api.chat.emojis());
	}

	return catalog;
}
