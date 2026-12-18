import { describe, expect, it } from 'vitest';
import { isCopyableText } from './clipboard.ts';

describe('isCopyableText', () => {
	it('accepts strings up to 5,000 characters', () => {
		expect(isCopyableText('http://localhost:3000/sprints/1')).toBe(true);
		expect(isCopyableText('a'.repeat(5_000))).toBe(true);
	});

	it('rejects anything else', () => {
		expect(isCopyableText('a'.repeat(5_001))).toBe(false);
		expect(isCopyableText(42)).toBe(false);
		expect(isCopyableText(null)).toBe(false);
		expect(isCopyableText(undefined)).toBe(false);
	});
});
