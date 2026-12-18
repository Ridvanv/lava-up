import { describe, expect, it } from 'vitest';
import type { SpaceNode } from '#lib/features/sprints/space-tree.js';
import { projectOptions, spaceKeys, sprintDatesFor } from './plan-sprint';

const list = (id: string, key: string) => ({ id, name: id, key, sprints: [] });
const space = (id: string, isTeam = false): SpaceNode => ({
	id,
	name: id,
	isTeam,
	planningGroupId: null,
	docs: [],
	lists: [list(`${id}-web`, 'WEB')],
	folders: [{ id: 'f', name: 'Clients', lists: [list(`${id}-app`, 'APP')] }]
});

describe('sprintDatesFor', () => {
	it('starts on the first Monday of a future month, two weeks long', () => {
		expect(sprintDatesFor('2027-01-01', '2026-12-05')).toEqual({
			startDate: '2027-01-04',
			endDate: '2027-01-17'
		});
	});

	it('starts today when the month has begun or is unknown', () => {
		expect(sprintDatesFor('2026-12-01', '2026-12-10').startDate).toBe('2026-12-10');
		expect(sprintDatesFor(null, '2026-12-05').startDate).toBe('2026-12-05');
	});
});

describe('projectOptions', () => {
	it('lists every project of the spaces except the team, with where it is', () => {
		const options = projectOptions([space('Team', true), space('Lava')]);

		expect(options.map((option) => option.where)).toEqual(['Lava', 'Lava › Clients']);
		expect(spaceKeys(space('Lava'))).toEqual(['WEB', 'APP']);
	});
});
