import { describe, expect, it } from 'vitest';
import { isAppUrl, isSafeExternalUrl, resolveAppUrl } from './navigation.ts';

describe('navigation rules', () => {
	it('allows the app origin only', () => {
		expect(isAppUrl('http://localhost:3000/dashboard', 'http://localhost:3000')).toBe(true);
		expect(isAppUrl('http://localhost:8080/', 'http://localhost:3000')).toBe(false);
		expect(isAppUrl('not a url', 'http://localhost:3000')).toBe(false);
	});

	it('opens only https links externally', () => {
		expect(isSafeExternalUrl('https://example.com')).toBe(true);
		expect(isSafeExternalUrl('http://example.com')).toBe(false);
		expect(isSafeExternalUrl('file:///etc/passwd')).toBe(false);
	});

	it('requires https once packaged', () => {
		expect(resolveAppUrl(undefined, false).origin).toBe('http://localhost:3000');
		expect(() => resolveAppUrl('http://localhost:3000', true)).toThrow();
		expect(() => resolveAppUrl('http://192.168.1.2:3000', false)).toThrow();
		expect(resolveAppUrl('https://app.example.com', true).origin).toBe('https://app.example.com');
	});
});
