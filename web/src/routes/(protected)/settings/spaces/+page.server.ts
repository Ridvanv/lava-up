import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import type {
	GroupResponse,
	UserResponse,
	WorkspaceMemberResponse,
	WorkspaceResponse
} from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

async function all<T>(pages: AsyncGenerator<T, void, undefined>): Promise<T[]> {
	const items: T[] = [];

	for await (const item of pages) items.push(item);

	return items;
}

const page = (cursor: string | undefined) => ({
	limit: 100,
	...(cursor === undefined ? {} : { cursor })
});

/**
 * Settings → Spaces. Without `?space=`: every space with its size, archived spaces, and what the
 * "New space" dialog needs. With it: that space's details, schedule, features, members, tags and
 * archived lists and folders.
 */
export const load: PageServerLoad = async ({ locals, url, parent, depends }) => {
	const me = locals.me;

	if (me === null || !me.permissions.includes('workspaces.manage'))
		error(403, 'Space settings are for admins and project managers.');
	depends('settings:space');
	const { spaces } = await parent();
	const api = locals.api.api;
	const seesUsers = me.permissions.includes('users.view');
	const users = seesUsers
		? all<UserResponse>(paginate((cursor) => api.users.list(page(cursor))))
		: Promise.resolve<UserResponse[]>([]);
	const id = url.searchParams.get('space');

	if (id === null || !spaces.some((space) => space.id === id)) {
		const [archived, people] = await Promise.all([
			all<WorkspaceResponse>(
				paginate((cursor) => api.workspaces.listWorkspaces({ archived: true, ...page(cursor) }))
			),
			users
		]);

		return {
			space: null,
			archivedSpaces: archived.filter((space) => space.archived_at !== null),
			people: people.filter((person) => person.status !== 'deactivated')
		};
	}

	const node = spaces.find((space) => space.id === id);
	const planning =
		node?.isTeam === true && node.planningGroupId !== null
			? api.workspaces.getWorkspacesPlanning(id).catch(() => null)
			: Promise.resolve(null);
	const [
		space,
		features,
		zone,
		scale,
		members,
		everyone,
		tags,
		archivedGroups,
		archivedFolders,
		plan
	] = await Promise.all([
		api.workspaces.getWorkspaces(id),
		api.workspaces.features(id),
		api.workspaces.getWorkspacesTimeZone(id),
		api.workspaces.getWorkspacesPointScale(id),
		all<WorkspaceMemberResponse>(
			paginate((cursor) => api.workspaces.listWorkspacesMembers(id, page(cursor)))
		),
		users,
		api.tags.list(id),
		all<GroupResponse>(
			paginate((cursor) => api.groups.listWorkspacesGroups(id, { archived: true, ...page(cursor) }))
		),
		api.workspaces.listWorkspacesFolders(id, { archived: true }),
		planning
	]);

	return {
		archivedSpaces: [],
		people: [],
		space: {
			...space,
			isTeam: node?.isTeam === true,
			features,
			timeZone: zone.time_zone,
			points: scale.values,
			tags: tags.items,
			archivedLists: archivedGroups.filter((group) => group.archived_at !== null),
			archivedFolders: archivedFolders.filter((folder) => folder.archived_at !== null),
			planning: plan === null ? null : { groupId: plan.group_id, members: plan.members },
			members: members.sort((left, right) => left.display_name.localeCompare(right.display_name)),
			candidates: everyone.filter(
				(user) =>
					user.status !== 'deactivated' && !members.some((member) => member.user_id === user.id)
			)
		}
	};
};
