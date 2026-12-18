import { describe, expect, it } from 'vitest';
import type { UserResponse } from '@lavaup/sdk/rest';
import { filterMembers, isEmail, nameFromEmail, parseEmails, statusCounts } from './members';

const user = (overrides: Partial<UserResponse>): UserResponse => ({
	id: overrides.email ?? 'id',
	email: 'a@x.io',
	display_name: 'A',
	role: 'developer',
	status: 'active',
	created_at: '2026-01-01T00:00:00Z',
	...overrides
});

describe('invite helpers', () => {
	it('derives a name from the email', () => {
		expect(nameFromEmail('jane.doe-smith@acme.com')).toBe('Jane Doe Smith');
		expect(nameFromEmail('bob42+test@x.io')).toBe('Bob42 Test');
		expect(nameFromEmail('  ')).toBe('');
	});

	it('parses pasted lists', () => {
		expect(parseEmails('A@x.io, b@y.io\nb@y.io;  c@z.io ')).toEqual(['a@x.io', 'b@y.io', 'c@z.io']);
	});

	it('checks email shape', () => {
		expect(isEmail('a@b.co')).toBe(true);
		expect(isEmail('a@b')).toBe(false);
	});
});

describe('filterMembers', () => {
	const users = [
		user({ email: 'z@x.io', display_name: 'Zed', status: 'invited' }),
		user({ email: 'b@x.io', display_name: 'Bea', role: 'admin' }),
		user({ email: 'a@x.io', display_name: 'Al', status: 'deactivated' }),
		user({ email: 'c@x.io', display_name: 'Cy' })
	];

	it('orders active, invited, deactivated, then by name', () => {
		expect(filterMembers(users, '', 'all').map((item) => item.display_name)).toEqual([
			'Bea',
			'Cy',
			'Zed',
			'Al'
		]);
	});

	it('filters by status and searches name, email and role', () => {
		expect(filterMembers(users, '', 'invited').map((item) => item.display_name)).toEqual(['Zed']);
		expect(filterMembers(users, 'admin', 'all').map((item) => item.display_name)).toEqual(['Bea']);
		expect(filterMembers(users, 'C@X', 'all').map((item) => item.display_name)).toEqual(['Cy']);
	});

	it('counts by status', () => {
		expect(statusCounts(users)).toEqual({ all: 4, active: 2, invited: 1, deactivated: 1 });
	});
});
