import { AbortedError } from '@lavaup/sdk';
import type { SearchHitResponse, TaskResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import { RequestSlot } from '#lib/providers/shared/request-slot.js';

export type SearchSpace = { readonly id: string; readonly name: string };

export type SearchResult = SearchHitResponse & { readonly spaceName: string };

export const MIN_QUERY_LENGTH = 2;

/** Global search across every space the user can open (one request per space, newest query wins). */
export class SearchState {
	results = $state<SearchResult[]>([]);
	isLoading = $state(false);
	failed = $state(false);

	readonly #app: AppProviderClass;
	readonly #slot = new RequestSlot();

	constructor(app: AppProviderClass) {
		this.#app = app;
	}

	async run(raw: string, spaces: readonly SearchSpace[]): Promise<void> {
		const query = raw.trim();

		if (query.length < MIN_QUERY_LENGTH) {
			this.#slot.abort();
			this.results = [];
			this.isLoading = false;
			this.failed = false;

			return;
		}
		const signal = this.#slot.begin();

		this.isLoading = true;
		try {
			const pages = await Promise.all(
				spaces.map(async (space) => {
					const page = await this.#app.api.search.search(
						space.id,
						{ q: query, limit: 8 },
						{ signal }
					);

					return page.items.map((hit) => ({ ...hit, spaceName: space.name }));
				})
			);

			if (!this.#slot.isCurrent(signal)) return;
			this.results = pages.flat();
			this.failed = false;
		} catch (error) {
			if (error instanceof AbortedError || !this.#slot.isCurrent(signal)) return;
			this.results = [];
			this.failed = true;
		} finally {
			if (this.#slot.isCurrent(signal)) this.isLoading = false;
		}
	}

	/** The full task, to find the sprint it belongs to. */
	task(id: string): Promise<TaskResponse> {
		return this.#app.api.tasks.get(id);
	}

	dispose(): void {
		this.#slot.abort();
	}
}
