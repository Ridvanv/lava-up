import { describe, expect, it } from 'vitest';
import { share } from './download';

describe('share', () => {
	it('is a capped whole percent', () => {
		expect(share(1, 3)).toBe(33);
		expect(share(5, 0)).toBe(0);
		expect(share(9, 3)).toBe(100);
	});
});
