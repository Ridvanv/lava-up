import { describe, expect, it } from 'vitest';
import { passwordError, passwordStrength, tokenFromHash } from './password-token';

describe('tokenFromHash', () => {
	it('reads the token from the fragment', () => {
		expect(tokenFromHash('#token=abc.def')).toBe('abc.def');
		expect(tokenFromHash('token=xyz')).toBe('xyz');
	});

	it('returns null without a token', () => {
		expect(tokenFromHash('')).toBeNull();
		expect(tokenFromHash('#token=')).toBeNull();
		expect(tokenFromHash('#other=1')).toBeNull();
	});
});

describe('passwordError', () => {
	it('enforces the length rule and the confirmation', () => {
		expect(passwordError('short', 'short')).toMatch(/at least 12/);
		expect(passwordError('long enough pass', 'long enough pas')).toMatch(/match/);
		expect(passwordError('long enough pass', 'long enough pass')).toBeNull();
	});
});

describe('passwordStrength', () => {
	it('grows with length and variety', () => {
		expect(passwordStrength('')).toBe(0);
		expect(passwordStrength('short')).toBe(1);
		expect(passwordStrength('alllowercaseletters')).toBe(2);
		expect(passwordStrength('Mixed-Case-12')).toBe(3);
		expect(passwordStrength('a much longer passphrase here')).toBe(4);
	});
});
