import { describe, expect, it } from 'vitest';
import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
import { elapsed, filterModels, listsOf, projectsOf, providerInfo, scopeLabel } from './ai-options';

const list = (id: string) => ({ id, name: id, key: id.toUpperCase(), sprints: [] });
const space: SpaceNode = {
	id: 's',
	name: 'Space',
	folders: [{ id: 'f', name: 'Folder', lists: [list('a')] }],
	lists: [list('b')],
	isTeam: false,
	planningGroupId: null,
	docs: []
};

describe('ai options', () => {
	it('finds providers', () => {
		expect(providerInfo('groq')?.name).toBe('Groq');
		expect(providerInfo(null)).toBeNull();
	});

	it('puts prefix matches first', () => {
		expect(filterModels(['gpt-5', 'o3', 'chatgpt-4o'], 'gpt')).toEqual(['gpt-5', 'chatgpt-4o']);
		expect(filterModels(['a', 'b'], ' ')).toEqual(['a', 'b']);
	});

	it('lists projects and their lists', () => {
		expect(projectsOf(space).map((project) => project.id)).toEqual(['f', null]);
		expect(listsOf(space, 'f').map((item) => item.id)).toEqual(['a']);
		expect(listsOf(space, null).map((item) => item.id)).toEqual(['b']);
	});

	it('names the scope', () => {
		expect(scopeLabel(['S1', 'S2'], false)).toBe('S1 + S2');
		expect(scopeLabel([], true)).toBe('Backlog');
		expect(scopeLabel(['S1'], true)).toBe('S1 + backlog');
	});

	it('formats elapsed time', () => {
		expect(elapsed(12)).toBe('12 s');
		expect(elapsed(65)).toBe('1:05');
	});
});
