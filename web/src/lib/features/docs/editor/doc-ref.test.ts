import { describe, expect, it } from 'vitest';
import { docRefKind, docRefPath } from './doc-ref';

const ORIGIN = 'https://app.example.com';

describe('docRefKind', () => {
	it('knows links into the app', () => {
		expect(docRefKind(`${ORIGIN}/tasks/abc`, ORIGIN)).toBe('task');
		expect(docRefKind(`${ORIGIN}/sprints/abc`, ORIGIN)).toBe('sprint');
		expect(docRefKind(`${ORIGIN}/spaces/s/docs/d`, ORIGIN)).toBe('doc');
		expect(docRefKind(`${ORIGIN}/spaces/s/lists/l/overview`, ORIGIN)).toBe('list');
	});

	it('ignores other sites, other pages and bad addresses', () => {
		expect(docRefKind('https://elsewhere.com/tasks/abc', ORIGIN)).toBeNull();
		expect(docRefKind(`${ORIGIN}/settings`, ORIGIN)).toBeNull();
		expect(docRefKind('not a url', ORIGIN)).toBeNull();
	});
});

describe('docRefPath', () => {
	it('keeps the path, query and hash', () => {
		expect(docRefPath(`${ORIGIN}/tasks/abc?tab=1#x`)).toBe('/tasks/abc?tab=1#x');
	});
});
