import { paginate } from '@lavaup/sdk';
import type { UserResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** Settings → Overview: the workspace at a glance, sized to what the viewer may see. */
export const load: PageServerLoad = async ({ locals }) => {
	const permissions = locals.me?.permissions ?? [];
	const api = locals.api.api;
	const people: UserResponse[] = [];
	const [teams, integrations] = await Promise.all([
		api.teams.list().catch(() => []),
		permissions.includes('users.manage') ? api.settings.integrations().catch(() => null) : null,
		permissions.includes('users.view')
			? (async () => {
					for await (const person of paginate((cursor) =>
						api.users.list({ limit: 100, ...(cursor === undefined ? {} : { cursor }) })
					))
						people.push(person);
				})()
			: null
	]);

	return {
		teams: teams.length,
		people: permissions.includes('users.view')
			? {
					active: people.filter((person) => person.status === 'active').length,
					invited: people.filter((person) => person.status === 'invited').length,
					admins: people.filter((person) => person.role === 'admin' && person.status === 'active')
						.length
				}
			: null,
		integrations:
			integrations === null
				? null
				: {
						github: integrations.github.connected,
						onedrive: integrations.onedrive.connected,
						push: integrations.push.configured,
						email: integrations.email.host !== ''
					}
	};
};
