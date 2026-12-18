import type { LavaUpClient } from '@lavaup/sdk';
import type { Role, TeamResponse, UserResponse } from '@lavaup/sdk/rest';

export const ROLE_LABELS: Readonly<Record<Role, string>> = {
	admin: 'Admin',
	project_manager: 'Project manager',
	product_owner: 'Product owner',
	developer: 'Developer'
};

type Api = LavaUpClient['api'];

// Profile cards open often (every avatar), so each person and the team list are fetched once per page load.
const people = new Map<string, Promise<UserResponse | null>>();
let teams: Promise<TeamResponse[]> | null = null;

/** The person's account (email, role); `null` when the viewer may not see users or the lookup fails. */
export function loadPerson(
	api: Api,
	userId: string,
	mayView: boolean
): Promise<UserResponse | null> {
	if (!mayView) return Promise.resolve(null);

	let entry = people.get(userId);

	if (entry === undefined) {
		entry = api.users.get(userId).catch(() => null);
		people.set(userId, entry);
	}

	return entry;
}

/** The teams the person is in (everyone may see teams). */
export async function loadTeamsOf(api: Api, userId: string): Promise<TeamResponse[]> {
	teams ??= api.teams.list().catch(() => {
		teams = null;

		return [];
	});

	return (await teams).filter((team) => team.members.some((member) => member.user_id === userId));
}
