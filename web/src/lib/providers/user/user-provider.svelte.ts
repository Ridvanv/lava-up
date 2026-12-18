import { getContext } from 'svelte';
import { isApiError } from '@lavaup/sdk';
import type { MeResponse, Permission } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

export const USER_CONTEXT = Symbol('userContext');

export type LoginOutcome =
	| { readonly status: 'authenticated' }
	| { readonly status: 'two_factor_required'; readonly expiresAt: string };

/** The signed-in user. Permissions are UI hints; the backend enforces them. */
export class UserProviderClass {
	me = $state<MeResponse | null>(null);
	isLoading = $state(false);
	/** Why the session ended: a deliberate logout navigates itself; anything else is handled by the guard. */
	endedBy = $state<'logout' | 'unauthenticated' | null>(null);

	isAuthenticated = $derived(this.me !== null);
	permissions = $derived<readonly Permission[]>(this.me?.permissions ?? []);

	readonly #app: AppProviderClass;
	readonly #stopUnauthenticated: () => void;
	#challengeToken: string | null = null; // in memory only, never URL or storage

	constructor(app: AppProviderClass, initial: MeResponse | null) {
		this.#app = app;
		this.me = initial;
		this.#stopUnauthenticated = app.onUnauthenticated(() => this.reset('unauthenticated'));
	}

	get hasPendingChallenge(): boolean {
		return this.#challengeToken !== null;
	}

	can(permission: Permission): boolean {
		return this.permissions.includes(permission);
	}

	hydrate(me: MeResponse | null): void {
		this.me = me;
		if (me !== null) this.endedBy = null;
	}

	async login(email: string, password: string): Promise<LoginOutcome> {
		this.isLoading = true;
		try {
			const result = await this.#app.api.auth.login({ email, password });

			if (result.status === 'two_factor_required') {
				this.#challengeToken = result.challenge_token;

				return { status: 'two_factor_required', expiresAt: result.expires_at };
			}
			await this.refresh(); // /auth/me adds permissions and workspace access
			this.endedBy = null;

			return { status: 'authenticated' };
		} finally {
			this.isLoading = false;
		}
	}

	/** The second sign-in step: a code from the authenticator app, or one recovery code. */
	async verifyTwoFactor(secret: { code: string } | { recoveryCode: string }): Promise<void> {
		const challenge = this.#challengeToken;

		if (challenge === null) throw new Error('No sign-in is waiting for a code.');
		this.isLoading = true;
		try {
			await this.#app.api.auth.loginTwoFactor(
				'code' in secret
					? { challenge_token: challenge, code: secret.code }
					: { challenge_token: challenge, recovery_code: secret.recoveryCode }
			);
			this.#challengeToken = null;
			await this.refresh();
			this.endedBy = null;
		} finally {
			this.isLoading = false;
		}
	}

	/** Forget a pending two-factor challenge (the user went back to the password step). */
	cancelChallenge(): void {
		this.#challengeToken = null;
	}

	async refresh(): Promise<void> {
		try {
			this.me = await this.#app.api.auth.meAuthMe();
		} catch (error) {
			if (isApiError(error, 'unauthenticated')) {
				this.reset('unauthenticated');

				return;
			}
			throw error;
		}
	}

	/** Clears local state even when the request fails: logout always clears memory. */
	async logout(): Promise<void> {
		try {
			await this.#app.api.auth.logout();
		} finally {
			this.reset('logout');
		}
	}

	reset(reason: 'logout' | 'unauthenticated' | null = null): void {
		this.me = null;
		this.endedBy = reason;
		this.#challengeToken = null;
	}

	dispose(): void {
		this.#stopUnauthenticated();
	}
}

export function getUserProvider(): UserProviderClass {
	const provider = getContext<UserProviderClass | undefined>(USER_CONTEXT);

	if (provider === undefined) {
		throw new Error('UserProvider not found: place it inside <AppProvider>.');
	}

	return provider;
}
