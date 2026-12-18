/** Shortest password the backend accepts (NIST length rule, backend `password::policy`). */
export const MIN_PASSWORD = 12;

export const MAX_PASSWORD = 128;

/**
 * The one-time token from an emailed link. It travels in the fragment (`#token=`), so it never
 * reaches a server log or a Referer header.
 */
export function tokenFromHash(hash: string): string | null {
	const token = new URLSearchParams(hash.replace(/^#/, '')).get('token');

	return token === null || token.trim() === '' ? null : token.trim();
}

export function passwordError(password: string, confirm: string): string | null {
	const length = Array.from(password).length;

	if (length < MIN_PASSWORD) return `Use at least ${String(MIN_PASSWORD)} characters.`;
	if (length > MAX_PASSWORD) return `Use at most ${String(MAX_PASSWORD)} characters.`;
	if (password !== confirm) return "The passwords don't match.";

	return null;
}

/** 0–4, by length and character variety: a hint only, the backend rule is length. */
export function passwordStrength(password: string): number {
	if (password === '') return 0;

	const length = Array.from(password).length;
	const variety = [/[a-z]/, /[A-Z]/, /\d/, /[^A-Za-z0-9]/].filter((rule) =>
		rule.test(password)
	).length;

	if (length < MIN_PASSWORD) return 1;
	if (length >= 20 || (length >= 16 && variety >= 3)) return 4;
	if (variety >= 3) return 3;

	return 2;
}
