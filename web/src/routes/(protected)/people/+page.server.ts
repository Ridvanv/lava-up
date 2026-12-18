import { paginate } from '@lavaup/sdk';
import type { UserResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

async function collect<T>(pages: AsyncGenerator<T, void, undefined>): Promise<T[]> {
	const items: T[] = [];

	for await (const item of pages) items.push(item);

	return items;
}

/**
 * People & Teams: the company's teams (everyone sees them) and, for those who may see users, the
 * people directory with the teams each person is in.
 */
export const load: PageServerLoad = async ({ locals }) => {
	const api = locals.api.api;
	const seesPeople = locals.me?.permissions.includes('users.view') ?? false;
	const [teams, people] = await Promise.all([
		api.teams.list(),
		seesPeople
			? collect(
					paginate((cursor) =>
						api.users.list({ limit: 100, ...(cursor === undefined ? {} : { cursor }) })
					)
				)
			: Promise.resolve<UserResponse[]>([])
	]);

	return {
		teams,
		seesPeople,
		people: people
			.filter((person) => person.status !== 'deactivated')
			.sort((left, right) => left.display_name.localeCompare(right.display_name))
	};
};
