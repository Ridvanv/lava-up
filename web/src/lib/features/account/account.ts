import { MAX_PASSWORD, MIN_PASSWORD } from '#lib/features/auth/password-token.js';

/** Why the change-password form can't be sent yet, or null when it can. */
export function passwordProblem(current: string, next: string, confirm: string): string | null {
	if (current === '') return 'Enter your current password.';
	if (next.length < MIN_PASSWORD)
		return `The new password needs at least ${String(MIN_PASSWORD)} characters.`;
	if (next.length > MAX_PASSWORD) return `At most ${String(MAX_PASSWORD)} characters.`;
	if (next === current) return 'Choose a password you have not used here.';
	if (next !== confirm) return 'The two new passwords differ.';

	return null;
}

/** Recovery codes as a text file, one per line, for "Download". */
export function recoveryCodesFile(codes: readonly string[], email: string): string {
	return [
		`Lava Up recovery codes for ${email}`,
		'Each code signs you in once when you cannot use your authenticator app.',
		'',
		...codes
	].join('\n');
}
