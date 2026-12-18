import { describe, expect, it } from 'vitest';
import { initials } from './initials';

describe('initials', () => {
	it('uses first and last name', () => {
		expect(initials('Alex  Mercer')).toBe('AM');
	});
	it('uses two letters of a single name', () => {
		expect(initials('admin')).toBe('AD');
	});
	it('falls back to the email', () => {
		expect(initials('', 'x@y.z')).toBe('X');
	});
});
