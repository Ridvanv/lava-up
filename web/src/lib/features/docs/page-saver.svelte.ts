import { isApiError } from '@lavaup/sdk';
import type { PageResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

export type SaveStatus =
	'saved' | 'unsaved' | 'saving' | 'failed' | 'conflict' | 'offline' | 'read_only' | 'connecting';

/** How long typing pauses before a save. */
const QUIET_MS = 700;

/**
 * Saves one page as you type: edits wait for a pause, then one save at a time sends the latest
 * title and body with the version it builds on. A save from elsewhere in between answers
 * `stale_version`; the page then asks to reload instead of overwriting it.
 *
 * While the body is co-edited live (`live`), only the title goes through here. The title is not
 * part of the shared document, so the latest title wins: a `stale_version` is retried once on the
 * version the server names.
 */
export class PageSaver {
	status = $state<SaveStatus>('saved');
	savedAt = $state<string>('');
	readonly #app: AppProviderClass;
	readonly #pageId: string;
	#version: number;
	#title: string;
	#body: string;
	#savedTitle: string;
	#savedBody: string;
	#timer: ReturnType<typeof setTimeout> | null = null;
	#running: Promise<void> = Promise.resolve();
	readonly #onSaved: (page: PageResponse) => void;
	/** The body is co-edited live: never sent from here. */
	live = false;

	constructor(app: AppProviderClass, page: PageResponse, onSaved: (page: PageResponse) => void) {
		this.#app = app;
		this.#pageId = page.id;
		this.#version = page.version;
		this.#title = page.title;
		this.#body = page.body;
		this.#savedTitle = page.title;
		this.#savedBody = page.body;
		this.savedAt = page.updated_at;
		this.#onSaved = onSaved;
	}

	setTitle(title: string): void {
		this.#title = title;
		this.#schedule();
	}

	setBody(body: string): void {
		this.#body = body;
		this.#schedule();
	}

	/** Saves now (leaving the page, switching pages). */
	flush(): Promise<void> {
		if (this.#timer !== null) clearTimeout(this.#timer);
		this.#timer = null;
		this.#running = this.#running.then(() => this.#save());

		return this.#running;
	}

	#schedule(): void {
		if (this.status === 'conflict') return;
		this.status = 'unsaved';
		if (this.#timer !== null) clearTimeout(this.#timer);
		this.#timer = setTimeout(() => void this.flush(), QUIET_MS);
	}

	async #save(): Promise<void> {
		const title = this.#title.trim() === '' ? 'Untitled' : this.#title.trim();
		const body = this.#body;
		const changed = {
			...(title === this.#savedTitle ? {} : { title }),
			...(this.live || body === this.#savedBody ? {} : { body })
		};

		if (Object.keys(changed).length === 0 || this.status === 'conflict') {
			if (this.status !== 'conflict') this.status = 'saved';

			return;
		}
		this.status = 'saving';
		try {
			const page = await this.#edit(changed);

			this.#version = page.version;
			this.#savedTitle = page.title;
			this.#savedBody = body;
			this.savedAt = page.updated_at;
			const latestTitle = this.#title.trim() === '' ? 'Untitled' : this.#title.trim();

			this.status =
				latestTitle !== this.#savedTitle || (!this.live && this.#body !== this.#savedBody)
					? 'unsaved'
					: 'saved';
			this.#onSaved(page);
		} catch (problem) {
			this.status = isApiError(problem, 'stale_version') ? 'conflict' : 'failed';
		}
	}

	async #edit(changed: { title?: string; body?: string }): Promise<PageResponse> {
		try {
			return await this.#app.api.docs.edit(this.#pageId, { version: this.#version, ...changed });
		} catch (problem) {
			const current = isApiError(problem, 'stale_version')
				? Number(problem.fields?.current_version)
				: Number.NaN;

			if (!this.live || changed.body !== undefined || !Number.isInteger(current)) throw problem;
			this.#version = current;

			return this.#app.api.docs.edit(this.#pageId, { version: current, ...changed });
		}
	}
}
