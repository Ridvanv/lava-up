import { describe, expect, it } from 'vitest';
import { safeRedirectTarget } from './safe-redirect';

describe('safeRedirectTarget', () => {
	it('keeps same-origin relative paths', () => {
		expect(safeRedirectTarget('/dashboard?tab=1')).toBe('/dashboard?tab=1');
	});

	it.each([
		null,
		undefined,
		'',
		'https://evil.example',
		'//evil.example',
		'/\\evil.example',
		'dashboard'
	])('falls back for %s', (value) => {
		expect(safeRedirectTarget(value)).toBe('/dashboard');
	});
});
