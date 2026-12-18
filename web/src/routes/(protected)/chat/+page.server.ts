import type { PageServerLoad } from './$types';

/** Chat: the channels the user can see, and the people they can message. */
export const load: PageServerLoad = async ({ locals, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();
	const [channels, people] = await Promise.all([api.chat.channels(), api.chat.people()]);

	return {
		channels,
		people,
		spaces: spaces
			.filter((space) => !space.isTeam)
			.map((space) => ({ id: space.id, name: space.name }))
	};
};
