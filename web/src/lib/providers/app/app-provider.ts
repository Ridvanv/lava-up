import { getContext } from 'svelte';
import { createLavaUpClient, type LavaUpClient } from '@lavaup/sdk';

export const APP_CONTEXT = Symbol('appContext');

/** API infrastructure only: no user state, no feature logic. */
export class AppProviderClass {
	readonly client: LavaUpClient;
	readonly api: LavaUpClient['api'];
	// Plain listener registry, not UI state.
	readonly #unauthenticatedListeners = new Set<() => void>();

	constructor(client: LavaUpClient) {
		this.client = client;
		this.api = client.api;
	}

	/** Called when a request stays 401 after the SDK's single refresh attempt. */
	onUnauthenticated(listener: () => void): () => void {
		this.#unauthenticatedListeners.add(listener);

		return () => this.#unauthenticatedListeners.delete(listener);
	}

	notifyUnauthenticated(): void {
		for (const listener of [...this.#unauthenticatedListeners]) listener();
	}

	dispose(): void {
		this.#unauthenticatedListeners.clear();
		this.client.live.events.stop();
	}
}

/** Browser client. Creating it during SSR is harmless: it sends nothing until a method runs. */
export function createAppProvider(): AppProviderClass {
	const provider: AppProviderClass = new AppProviderClass(
		createLavaUpClient({
			baseUrl: '/api/v1',
			auth: { kind: 'browser-cookie' },
			onUnauthenticated: () => provider.notifyUnauthenticated()
		})
	);

	return provider;
}

export function getAppProvider(): AppProviderClass {
	const provider = getContext<AppProviderClass | undefined>(APP_CONTEXT);

	if (provider === undefined) {
		throw new Error('AppProvider not found: wrap the tree in <AppProvider>.');
	}

	return provider;
}
