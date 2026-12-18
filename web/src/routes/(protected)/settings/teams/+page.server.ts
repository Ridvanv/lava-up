import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type { UserResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/**
 * Settings → Teams: the admin view of teams. Besides the teams and people it loads, for every
 * list, which teams have access to it (the access matrix).
 */
export const load: PageServerLoad = async ({ locals, parent, depends }) => {
	const me = locals.me;

	if (me === null || !me.permissions.includes('groups.manage'))
		error(403, 'Team access is for admins and project managers.');
	depends('settings:teams');
	const api = locals.api.api;
	const { spaces } = await parent();
	const lists = spaces.flatMap((space) =>
		[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map((list) => ({
			id: list.id,
			name: list.name,
			key: list.key,
			spaceId: space.id,
			spaceName: space.name
		}))
	);
	const people: UserResponse[] = [];
	const [teams, access] = await Promise.all([
		api.teams.list(),
		Promise.all(
			lists.map(async (list) => ({
				listId: list.id,
				teamIds: (await api.groups.listTeams(list.id)).map((team) => team.id)
			}))
		),
		me.permissions.includes('users.view')
			? (async () => {
					for await (const person of paginate((cursor) =>
						api.users.list({ limit: 100, ...(cursor === undefined ? {} : { cursor }) })
					))
						people.push(person);
				})()
			: Promise.resolve()
	]);

	return {
		teams: teams.sort((left, right) => left.name.localeCompare(right.name)),
		lists,
		access: Object.fromEntries(access.map((entry) => [entry.listId, entry.teamIds])),
		people: people
			.filter((person) => person.status !== 'deactivated')
			.sort((left, right) => left.display_name.localeCompare(right.display_name))
	};
};
