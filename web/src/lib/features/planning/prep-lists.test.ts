import type { PrepListResponse } from '@lavaup/sdk/rest';
import { describe, expect, it } from 'vitest';
import { defaultPrepList, prepListFor, stepsFromText } from './prep-lists';

const list = (id: string, projectIds: string[]): PrepListResponse => ({
	id,
	name: id,
	steps: [`${id} step`],
	project_ids: projectIds,
	updated_at: '2026-12-01T00:00:00Z'
});

describe('prep lists', () => {
	const lists = [list('client', ['acme']), list('internal', ['ops']), list('standard', [])];

	it("starts a project's sprints with its default list, else a general list", () => {
		expect(prepListFor(lists, 'ops')?.id).toBe('internal');
		expect(prepListFor(lists, 'other')?.id).toBe('standard');
		expect(prepListFor(lists, null)?.id).toBe('standard');
		expect(prepListFor([], 'ops')).toBeNull();
		expect(prepListFor([list('client', ['acme'])], null)?.id).toBe('client');
	});

	it('finds the default of a project only', () => {
		expect(defaultPrepList(lists, 'acme')?.id).toBe('client');
		expect(defaultPrepList(lists, 'other')).toBeNull();
	});

	it('reads one step per line', () => {
		expect(stepsFromText(' Scope \n\n  Design\n')).toEqual(['Scope', 'Design']);
	});
});
