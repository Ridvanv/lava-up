import type { SprintResponse, SprintStatus } from '@lavaup/sdk/rest';

/** Sidebar tree: space = workspace, folder, list = group, sprints nested under their group. */
export type SprintNode = {
	readonly id: string;
	readonly name: string;
	readonly status: SprintStatus;
	readonly taskCount: number;
	readonly points: number;
};

export type ListNode = {
	readonly id: string;
	readonly name: string;
	readonly key: string;
	readonly sprints: readonly SprintNode[];
};

export type FolderNode = {
	readonly id: string;
	readonly name: string;
	readonly lists: readonly ListNode[];
};

export type SpaceNode = {
	readonly id: string;
	readonly name: string;
	readonly folders: readonly FolderNode[];
	readonly lists: readonly ListNode[]; // lists outside any folder
	/** The team space: shown above all spaces in the sidebar, holds the company's planning. */
	readonly isTeam: boolean;
	/** The team space's planning list (month overview and capacity), kept out of `lists`. */
	readonly planningGroupId: string | null;
	/** The space's own docs (not in a folder or list), newest first; only loaded for the team space. */
	readonly docs: readonly { readonly id: string; readonly name: string }[];
};

export function toSprintNode(sprint: SprintResponse): SprintNode {
	const tasks = sprint.progress.tasks;
	const points = sprint.progress.points;

	return {
		points: points.not_started + points.active + points.completed + points.cancelled,
		id: sprint.id,
		name: sprint.name,
		status: sprint.status,
		taskCount: tasks.not_started + tasks.active + tasks.completed + tasks.cancelled
	};
}

/** Where a sprint sits in the tree, for breadcrumbs. */
export function locateSprint(
	spaces: readonly SpaceNode[],
	sprintId: string
): { space: SpaceNode; folder: FolderNode | null; list: ListNode } | null {
	for (const space of spaces) {
		for (const list of space.lists) {
			if (list.sprints.some((sprint) => sprint.id === sprintId))
				return { space, folder: null, list };
		}
		for (const folder of space.folders) {
			for (const list of folder.lists) {
				if (list.sprints.some((sprint) => sprint.id === sprintId)) return { space, folder, list };
			}
		}
	}

	return null;
}

/** The sprint to open first: the first active one, else the first sprint anywhere. */
export function defaultSprintId(spaces: readonly SpaceNode[]): string | null {
	const all = spaces.flatMap((space) => [
		...space.lists,
		...space.folders.flatMap((folder) => folder.lists)
	]);
	const sprints = all.flatMap((list) => list.sprints);

	return (sprints.find((sprint) => sprint.status === 'active') ?? sprints[0])?.id ?? null;
}
