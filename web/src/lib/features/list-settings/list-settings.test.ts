import { describe, expect, it } from 'vitest';
import { hasOptions, moveId, nameProblem } from './list-settings';

describe('moveId', () => {
	it('moves an item up and down', () => {
		expect(moveId(['a', 'b', 'c'], 'b', -1)).toEqual(['b', 'a', 'c']);
		expect(moveId(['a', 'b', 'c'], 'b', 1)).toEqual(['a', 'c', 'b']);
	});

	it('leaves the edges alone', () => {
		expect(moveId(['a', 'b'], 'a', -1)).toEqual(['a', 'b']);
		expect(moveId(['a', 'b'], 'b', 1)).toEqual(['a', 'b']);
		expect(moveId(['a', 'b'], 'x', 1)).toEqual(['a', 'b']);
	});
});

describe('nameProblem', () => {
	it('needs a unique, non-empty name', () => {
		expect(nameProblem('  ', [])).toBe('Give it a name.');
		expect(nameProblem('Done', ['done'])).toBe('That name is already used here.');
		expect(nameProblem('x'.repeat(51), [])).toBe('At most 50 characters.');
		expect(nameProblem('In review', ['Done'])).toBeNull();
	});
});

describe('hasOptions', () => {
	it('is true for dropdown and labels only', () => {
		expect(hasOptions('dropdown')).toBe(true);
		expect(hasOptions('labels')).toBe(true);
		expect(hasOptions('text')).toBe(false);
	});
});
