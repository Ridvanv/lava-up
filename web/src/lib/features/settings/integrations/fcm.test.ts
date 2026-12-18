import { describe, expect, it } from 'vitest';
import { accountProblem } from './fcm';

describe('accountProblem', () => {
	it('accepts empty input as keeping the stored key', () => {
		expect(accountProblem('  ')).toBeNull();
	});

	it('rejects text that is not JSON', () => {
		expect(accountProblem('not json')).toMatch(/not valid JSON/);
	});

	it('rejects other key types', () => {
		expect(accountProblem('{"type":"authorized_user"}')).toMatch(/service_account/);
	});

	it('names missing fields', () => {
		expect(accountProblem('{"type":"service_account","client_email":"a@b"}')).toBe(
			'Missing private_key, token_uri.'
		);
	});

	it('accepts a complete key', () => {
		expect(
			accountProblem(
				JSON.stringify({
					type: 'service_account',
					client_email: 'push@demo.iam.gserviceaccount.com',
					private_key: '-----BEGIN PRIVATE KEY-----',
					token_uri: 'https://oauth2.googleapis.com/token'
				})
			)
		).toBeNull();
	});
});
