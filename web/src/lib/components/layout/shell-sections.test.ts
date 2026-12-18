import { describe, expect, it } from 'vitest';
import { DEFAULT_SECTIONS, parseSections } from './shell-state.svelte.js';

describe('parseSections', () => {
	it('falls back to everything shown', () => {
		expect(parseSections(null)).toEqual(DEFAULT_SECTIONS);
		expect(parseSections('not json')).toEqual(DEFAULT_SECTIONS);
		expect(parseSections('[]')).toEqual(DEFAULT_SECTIONS);
	});

	it('keeps saved booleans and ignores the rest', () => {
		expect(parseSections('{"chat":false,"team":"no"}')).toEqual({
			...DEFAULT_SECTIONS,
			chat: false
		});
	});
});
