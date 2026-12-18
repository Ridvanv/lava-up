import { describe, expect, it } from 'vitest';
import { spaceNameError } from './create-space';

describe('spaceNameError', () => {
	it('accepts a name and rejects a blank one', () => {
		expect(spaceNameError('Engineering')).toBeNull();
		expect(spaceNameError('  ')).not.toBeNull();
	});

	it('allows 100 characters and rejects 101', () => {
		expect(spaceNameError('a'.repeat(100))).toBeNull();
		expect(spaceNameError('a'.repeat(101))).not.toBeNull();
	});
});
