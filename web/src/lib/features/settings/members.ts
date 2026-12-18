import type { Role, UserResponse, UserStatus } from '@lavaup/sdk/rest';

export const ROLES: readonly Role[] = ['admin', 'project_manager', 'product_owner', 'developer'];

export const ROLE_LABELS: Readonly<Record<Role, string>> = {
	admin: 'Admin',
	project_manager: 'Project manager',
	product_owner: 'Product owner',
	developer: 'Developer'
};

export const ROLE_HINTS: Readonly<Record<Role, string>> = {
	admin: 'Everything, including members, integrations and the audit log.',
	project_manager: 'Runs sprints, statuses and spaces; deletes tasks.',
	product_owner: 'Owns the backlog and plans what comes next.',
	developer: 'Works on tasks assigned to them.'
};

export const STATUS_LABELS: Readonly<Record<UserStatus, string>> = {
	active: 'Active',
	invited: 'Invited',
	deactivated: 'Deactivated'
};

export type StatusFilter = 'all' | UserStatus;

const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export function isEmail(value: string): boolean {
	return EMAIL.test(value.trim());
}

/** "jane.doe-smith@acme.com" → "Jane Doe Smith": a starting point for the invitee's name. */
export function nameFromEmail(email: string): string {
	const local = email.trim().split('@')[0] ?? '';

	return local
		.split(/[._\-+]+/)
		.filter((part) => part !== '' && !/^\d+$/.test(part))
		.map((part) => part.charAt(0).toUpperCase() + part.slice(1).toLowerCase())
		.join(' ');
}

/** Emails pasted as a list (commas, spaces, new lines), de-duplicated, lower-cased. */
export function parseEmails(text: string): string[] {
	const seen: string[] = [];

	for (const raw of text.split(/[\s,;]+/)) {
		const email = raw.trim().toLowerCase();

		if (email !== '' && !seen.includes(email)) seen.push(email);
	}

	return seen;
}

export function filterMembers(
	users: readonly UserResponse[],
	query: string,
	status: StatusFilter
): UserResponse[] {
	const search = query.trim().toLowerCase();

	return users
		.filter((user) => status === 'all' || user.status === status)
		.filter(
			(user) =>
				search === '' ||
				user.display_name.toLowerCase().includes(search) ||
				user.email.toLowerCase().includes(search) ||
				ROLE_LABELS[user.role].toLowerCase().includes(search)
		)
		.sort(
			(left, right) =>
				order(left.status) - order(right.status) ||
				left.display_name.localeCompare(right.display_name)
		);
}

function order(status: UserStatus): number {
	return status === 'active' ? 0 : status === 'invited' ? 1 : 2;
}

export function statusCounts(users: readonly UserResponse[]): Record<StatusFilter, number> {
	return {
		all: users.length,
		active: users.filter((user) => user.status === 'active').length,
		invited: users.filter((user) => user.status === 'invited').length,
		deactivated: users.filter((user) => user.status === 'deactivated').length
	};
}

/** "12 Mar 2026" in the viewer's locale. */
export function joinedOn(iso: string): string {
	return new Date(iso).toLocaleDateString('en-GB', {
		day: 'numeric',
		month: 'short',
		year: 'numeric'
	});
}
