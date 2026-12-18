import { describe, expect, it } from 'vitest';
import { RequestSlot } from './request-slot';

describe('RequestSlot', () => {
	it('lets only the newest request write', () => {
		const slot = new RequestSlot();
		const first = slot.begin();
		const second = slot.begin();

		expect(first.aborted).toBe(true);
		expect(slot.isCurrent(first)).toBe(false);
		expect(slot.isCurrent(second)).toBe(true);
		slot.abort();
		expect(slot.isCurrent(second)).toBe(false);
	});
});
