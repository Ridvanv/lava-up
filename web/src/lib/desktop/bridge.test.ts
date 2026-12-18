import { afterEach, describe, expect, it, vi } from 'vitest';
import { getDesktopBridge } from './bridge';

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('getDesktopBridge', () => {
	it('is null in a browser', () => {
		vi.stubGlobal('window', {});

		expect(getDesktopBridge()).toBeNull();
	});

	it('returns the bridge when the shell exposes a valid one', () => {
		const copyText = vi.fn(() => Promise.resolve());

		vi.stubGlobal('window', { lavaUp: { version: 1, copyText } });

		expect(getDesktopBridge()?.version).toBe(1);
	});

	it('is null when the exposed bridge does not match the contract', () => {
		vi.stubGlobal('window', { lavaUp: { version: 2, copyText: () => Promise.resolve() } });
		expect(getDesktopBridge()).toBeNull();

		vi.stubGlobal('window', { lavaUp: { version: 1 } });
		expect(getDesktopBridge()).toBeNull();
	});
});
