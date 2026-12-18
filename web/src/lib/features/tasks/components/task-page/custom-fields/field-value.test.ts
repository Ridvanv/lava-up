import { describe, expect, it } from 'vitest';
import { asList, asText, fieldValue, parseNumber } from './field-value';

describe('field values', () => {
	it('finds and reads a value', () => {
		const values = [{ field_id: 'f1', kind: 'number' as const, value: 4 }];

		expect(fieldValue(values, 'f1')).toBe(4);
		expect(fieldValue(values, 'f2')).toBeUndefined();
		expect(asText(4)).toBe('4');
		expect(asText(undefined)).toBe('');
		expect(asList(['a'])).toEqual(['a']);
		expect(asList('a')).toEqual([]);
	});

	it('parses numbers', () => {
		expect(parseNumber('2,5')).toBe(2.5);
		expect(parseNumber('')).toBeNull();
		expect(parseNumber('abc')).toBeUndefined();
	});
});
