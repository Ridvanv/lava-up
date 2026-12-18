import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type { UserResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** Everyone with an account, including invited and deactivated people (users.view). */
export const load: PageServerLoad = async ({ locals }) => {
	if (!(locals.me?.permissions.includes('users.view') ?? false))
		error(403, 'Members are for admins.');
	const api = locals.api.api;
	const members: UserResponse[] = [];

	for await (const member of paginate((cursor) =>
		api.users.list({ limit: 100, ...(cursor === undefined ? {} : { cursor }) })
	))
		members.push(member);

	return { members };
};
