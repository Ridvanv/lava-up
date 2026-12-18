import { describe, expect, it } from 'vitest';
import { isEnabled, parseScale, roleLabel, timeZones, toggled } from './space-settings';

describe('space settings helpers', () => {
	it('parses a point scale', () => {
		expect(parseScale('8, 1 2,3 5 1')).toEqual({ values: [1, 2, 3, 5, 8] });
		expect(parseScale('')).toEqual({ error: 'Add at least one value.' });
		expect(parseScale('1, 2.5')).toEqual({ error: 'Use whole numbers from 0 to 100.' });
		expect(parseScale('101')).toEqual({ error: 'Use whole numbers from 0 to 100.' });
	});

	it('switches one feature and sends the whole set', () => {
		const next = toggled([{ feature: 'docs', enabled: true }], 'dashboards', true);

		expect(isEnabled(next, 'docs')).toBe(true);
		expect(isEnabled(next, 'dashboards')).toBe(true);
		expect(isEnabled(next, 'sharing')).toBe(false);
		expect(next).toHaveLength(6);
	});

	it('labels roles and lists zones', () => {
		expect(roleLabel('manage')).toBe('Full role');
		expect(timeZones()[0]).toBe('UTC');
	});
});
