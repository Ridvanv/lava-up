import { ApiError } from '@lavaup/sdk';

/** Digits only, at most six: "123 456" and "123-456" both become "123456". */
export function normalizeOtp(input: string): string {
	return input.replace(/\D/g, '').slice(0, 6);
}

export type TwoFactorFailure = { readonly message: string; readonly restart: boolean };

/** What the code step shows after a failed check. `restart`: the challenge is gone, sign in again. */
export function describeTwoFactorError(error: unknown): TwoFactorFailure {
	if (error instanceof ApiError) {
		if (error.code === 'too_many_requests')
			return { message: 'Too many attempts. Wait a moment and try again.', restart: false };
		if (error.code === 'login_challenge_expired')
			return { message: 'This sign-in expired. Enter your password again.', restart: true };
		if (error.code === 'invalid_two_factor_code')
			return { message: 'That code is incorrect or was already used.', restart: false };
		if (error.code === 'invalid_credentials')
			return { message: 'Too many wrong codes. Sign in again.', restart: true };
		if (error.status < 500) return { message: error.message, restart: false };
	}

	return { message: "Can't reach Lava Up. Check your connection and try again.", restart: false };
}

/** The base32 secret in groups of four, easier to type into an authenticator by hand. */
export function groupSecret(secret: string): string {
	return (secret.replace(/\s/g, '').match(/.{1,4}/g) ?? []).join(' ');
}
