import { describe, expect, it } from 'vitest';
import type { TeamResponse } from '@lavaup/sdk/rest';
import { filterTeams, peopleCount, teamInitials } from './teams';

const team = (name: string, people: string[]): TeamResponse => ({
	id: name,
	name,
	color: '#7b68ee',
	description: null,
	created_at: '2026-12-05T00:00:00Z',
	list_count: 0,
	members: people.map((person) => ({
		user_id: person,
		display_name: person,
		email: `${person.toLowerCase()}@example.com`,
		status: 'active'
	}))
});

describe('teams', () => {
	it('takes up to two initials', () => {
		expect(teamInitials('frontend')).toBe('F');
		expect(teamInitials(' Product  Design team')).toBe('PD');
		expect(teamInitials('')).toBe('?');
	});

	it('finds teams by name or by their people', () => {
		const teams = [team('Frontend', ['Ann']), team('Design', ['Bob'])];

		expect(filterTeams(teams, 'front').map((item) => item.name)).toEqual(['Frontend']);
		expect(filterTeams(teams, 'BOB').map((item) => item.name)).toEqual(['Design']);
		expect(filterTeams(teams, '  ')).toHaveLength(2);
	});

	it('counts people', () => {
		expect(peopleCount(1)).toBe('1 person');
		expect(peopleCount(3)).toBe('3 people');
	});
});
