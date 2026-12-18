import { ApiError, NetworkError, TimeoutError } from '@lavaup/sdk';

export type LoginFieldErrors = { email?: string; password?: string };

export type LoginFailure =
	| { kind: 'credentials'; message: string }
	| { kind: 'rate_limited'; message: string; retryAfterSeconds: number }
	| { kind: 'fields'; message: string; fields: LoginFieldErrors }
	| { kind: 'unreachable'; message: string };

const GENERIC = 'Invalid email or password, or the account is temporarily locked.';
const UNREACHABLE = "Can't reach Lava Up. Check your connection and try again.";
const EMAIL_SHAPE = /^[^\s@]+@[^\s@]+$/;

/** Cheap UX checks only (required, email shape); the backend stays authoritative. */
export function validateLogin(email: string, password: string): LoginFieldErrors {
	const errors: LoginFieldErrors = {};

	if (email.trim() === '') errors.email = 'Enter your work email.';
	else if (!EMAIL_SHAPE.test(email.trim())) errors.email = 'Enter a valid email address.';
	if (password === '') errors.password = 'Enter your password.';

	return errors;
}

/** Maps a failed `user.login()` to what the form shows. */
export function describeLoginError(error: unknown): LoginFailure {
	if (error instanceof ApiError) {
		if (error.code === 'invalid_credentials') return { kind: 'credentials', message: GENERIC };
		if (error.code === 'too_many_requests') {
			return {
				kind: 'rate_limited',
				message: 'Too many attempts.',
				retryAfterSeconds: error.retryAfterSeconds ?? 30
			};
		}
		if (error.code === 'validation_error' && error.fields !== null) {
			const fields: LoginFieldErrors = {};

			if (error.fields['email'] !== undefined) fields.email = error.fields['email'];
			if (error.fields['password'] !== undefined) fields.password = error.fields['password'];

			return { kind: 'fields', message: error.message, fields };
		}
		if (error.status >= 500) return { kind: 'unreachable', message: UNREACHABLE };

		return { kind: 'credentials', message: error.message };
	}
	if (error instanceof NetworkError || error instanceof TimeoutError)
		return { kind: 'unreachable', message: UNREACHABLE };

	return { kind: 'unreachable', message: UNREACHABLE };
}

/** Notices from `?reason=`: only these fixed keys are read; URL text is never rendered. */
export const LOGIN_NOTICES: Readonly<Record<string, string>> = {
	session_ended: 'Your session ended, please log in again.',
	logged_out: 'You have been logged out.',
	activated: 'Your account is active. You can now log in.',
	password_reset: 'Your password was changed. You can now log in.'
};
