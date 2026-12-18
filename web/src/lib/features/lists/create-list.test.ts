import { describe, expect, it } from 'vitest';
import { listNameError, suggestListKey } from './create-list';

describe('listNameError', () => {
	it('accepts a name and rejects a blank one', () => {
		expect(listNameError('Web app')).toBeNull();
		expect(listNameError('   ')).not.toBeNull();
	});

	it('allows 100 characters and rejects 101', () => {
		expect(listNameError('a'.repeat(100))).toBeNull();
		expect(listNameError('a'.repeat(101))).not.toBeNull();
	});
});

describe('suggestListKey', () => {
	it('uses initials for several words', () => {
		expect(suggestListKey('Web app', [])).toBe('WA');
	});

	it('uses the first letters of one word', () => {
		expect(suggestListKey('Engineering', [])).toBe('ENGI');
	});

	it('numbers a key that is already in use', () => {
		expect(suggestListKey('Web app', ['WA'])).toBe('WA2');
		expect(suggestListKey('Web app', ['WA', 'WA2'])).toBe('WA3');
	});

	it('ignores case when comparing with taken keys', () => {
		expect(suggestListKey('web app', ['wa'])).toBe('WA2');
	});

	it('starts with a letter and falls back when the name has none', () => {
		expect(suggestListKey('2026 plan', [])).toMatch(/^[A-Z]/);
		expect(suggestListKey('!!', [])).toBe('LIST');
	});
});
