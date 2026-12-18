import type { LavaUpClient } from '@lavaup/sdk';
import type { HierarchyGroup, WorkspaceAccess } from '@lavaup/sdk/rest';
import { toSprintNode, type ListNode, type SpaceNode } from '#lib/features/sprints/space-tree.js';

async function toListNode(client: LavaUpClient, group: HierarchyGroup): Promise<ListNode> {
	const sprints = await client.api.sprints.list(group.id, { limit: 100 });

	return {
		id: group.id,
		name: group.name,
		key: group.key,
		sprints: sprints.items.map(toSprintNode)
	};
}

/** The team space's own docs (not in a folder, list or sprint), newest first: the sidebar lists them. */
async function teamDocs(
	client: LavaUpClient,
	workspaceId: string
): Promise<{ id: string; name: string }[]> {
	const page = await client.api.docs.listWorkspacesDocs(workspaceId, { limit: 100 });

	return page.items
		.filter((doc) => !doc.archived && doc.group_id === null && doc.folder_id === null)
		.sort((left, right) => right.updated_at.localeCompare(left.updated_at))
		.map((doc) => ({ id: doc.id, name: doc.name }));
}

/**
 * Loads the sidebar tree for every space the user can open: one hierarchy call per space and one
 * sprint list per group, all in parallel. Server-side only (per-request client).
 */
export async function loadSpaceTree(
	client: LavaUpClient,
	workspaces: readonly WorkspaceAccess[]
): Promise<SpaceNode[]> {
	return Promise.all(
		workspaces.map(async (workspace): Promise<SpaceNode> => {
			const hierarchy = await client.api.workspaces.hierarchy(workspace.workspace_id);
			const [lists, folders] = await Promise.all([
				Promise.all(hierarchy.root_groups.map((group) => toListNode(client, group))),
				Promise.all(
					hierarchy.folders
						.filter((folder) => folder.archived_at === null)
						.map(async (folder) => ({
							id: folder.id,
							name: folder.name,
							lists: await Promise.all(folder.groups.map((group) => toListNode(client, group)))
						}))
				)
			]);

			return {
				id: workspace.workspace_id,
				name: workspace.name,
				folders,
				lists,
				isTeam: hierarchy.is_team,
				planningGroupId: hierarchy.planning_group_id,
				docs: hierarchy.is_team ? await teamDocs(client, workspace.workspace_id) : []
			};
		})
	);
}
