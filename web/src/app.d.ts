import type { LavaUpClient } from '@lavaup/sdk';
import type { MeResponse } from '@lavaup/sdk/rest';

// See https://svelte.dev/docs/kit/types#app.d.ts
declare global {
	namespace App {
		interface Locals {
			/** Per-request SDK client that forwards the visitor's cookies (never shared between requests). */
			api: LavaUpClient;
			/** The signed-in user, or null. */
			me: MeResponse | null;
			/** The visitor had a login, but it could not be renewed (expired or revoked). */
			sessionEnded: boolean;
		}
	}
}

export {};
