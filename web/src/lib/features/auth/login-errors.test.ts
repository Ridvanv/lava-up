import { describe, expect, it } from 'vitest';
import { NetworkError } from '@lavaup/sdk';
import { describeLoginError, validateLogin } from './login-errors';

describe('validateLogin', () => {
	it('requires both fields and an email shape', () => {
		expect(validateLogin('', '')).toEqual({
			email: 'Enter your work email.',
			password: 'Enter your password.'
		});
		expect(validateLogin('nope', 'x')).toEqual({ email: 'Enter a valid email address.' });
		expect(validateLogin('a@b.co', 'x')).toEqual({});
	});
});

describe('describeLoginError', () => {
	it('treats network failures as unreachable', () => {
		expect(describeLoginError(new NetworkError('offline')).kind).toBe('unreachable');
	});
});
