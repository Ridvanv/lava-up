import { getContext } from 'svelte';
import type { SprintNode, SpaceNode } from '#lib/features/sprints/space-tree.js';

export const SHELL_CONTEXT = Symbol('shellContext');

/**
 * Where a new doc goes: a space, optionally one of its folders (projects) or one of its lists, and
 * optionally one of that list's sprints.
 */
export type DocPlace = {
	readonly spaceId: string;
	readonly folderId?: string | null;
	readonly listId: string | null;
	readonly sprintId: string | null;
};

export type SidebarSections = {
	readonly inbox: boolean;
	readonly myWork: boolean;
	readonly chat: boolean;
	readonly favorites: boolean;
	readonly team: boolean;
	readonly counts: boolean;
};

const SECTIONS_KEY = 'lavaup.sidebar.sections';

export const DEFAULT_SECTIONS: SidebarSections = {
	inbox: true,
	myWork: true,
	chat: true,
	favorites: true,
	team: true,
	counts: true
};

/** Reads the saved sections, falling back to everything shown. */
export function parseSections(raw: string | null): SidebarSections {
	if (raw === null) return DEFAULT_SECTIONS;
	try {
		const saved: unknown = JSON.parse(raw);

		if (typeof saved !== 'object' || saved === null) return DEFAULT_SECTIONS;
		const read = (key: keyof SidebarSections): boolean => {
			const value: unknown = Reflect.get(saved, key);

			return typeof value === 'boolean' ? value : DEFAULT_SECTIONS[key];
		};

		return {
			inbox: read('inbox'),
			myWork: read('myWork'),
			chat: read('chat'),
			favorites: read('favorites'),
			team: read('team'),
			counts: read('counts')
		};
	} catch {
		return DEFAULT_SECTIONS;
	}
}

function loadSections(): SidebarSections {
	return parseSections(
		typeof localStorage === 'undefined' ? null : localStorage.getItem(SECTIONS_KEY)
	);
}

/** Signed-in shell state: favourites (in memory in v1, Q2), the command palette, page actions. */
export class ShellState {
	favorites = $state<string[]>([]);
	paletteOpen = $state(false);
	/** Set by a page that can create tasks (the sprint List view); the palette's "Create task" calls it. */
	createTask = $state<(() => void) | null>(null);
	sidebarOpen = $state(true);
	/** Where the shell's "New doc" dialog creates a doc; `null` while it is closed. */
	newDoc = $state<DocPlace | null>(null);
	/** The sidebar tree, so any view can find a list's sprints (Sprints column, "Move to sprint"). */
	spaces = $state<readonly SpaceNode[]>([]);
	/** The sidebar's inline "New space" row is open (from the create menu or the palette). */
	creatingSpace = $state(false);
	/** A space whose inline "New list" row should open; the space clears it. */
	newListIn = $state<string | null>(null);
	/** Which sidebar sections are shown (Customize Sidebar), kept in this browser. */
	sidebarSections = $state<SidebarSections>(loadSections());

	setSection(key: keyof SidebarSections, shown: boolean): void {
		this.sidebarSections = { ...this.sidebarSections, [key]: shown };
		if (typeof localStorage !== 'undefined') {
			localStorage.setItem(SECTIONS_KEY, JSON.stringify(this.sidebarSections));
		}
	}

	/** Every sprint of a list (group), in tree order. */
	sprintsOf(groupId: string): readonly SprintNode[] {
		for (const space of this.spaces) {
			for (const list of [...space.lists, ...space.folders.flatMap((folder) => folder.lists)]) {
				if (list.id === groupId) return list.sprints;
			}
		}

		return [];
	}

	/** The space a list (group) belongs to. */
	spaceOf(groupId: string): SpaceNode | null {
		return (
			this.spaces.find((space) =>
				[...space.lists, ...space.folders.flatMap((folder) => folder.lists)].some(
					(list) => list.id === groupId
				)
			) ?? null
		);
	}

	listName(groupId: string): string | null {
		for (const space of this.spaces) {
			for (const list of [...space.lists, ...space.folders.flatMap((folder) => folder.lists)]) {
				if (list.id === groupId) return list.name;
			}
		}

		return null;
	}

	/** ClickUp's "current sprint" of a list: its active sprint. */
	currentSprintOf(groupId: string): SprintNode | null {
		return this.sprintsOf(groupId).find((sprint) => sprint.status === 'active') ?? null;
	}

	isFavorite(id: string): boolean {
		return this.favorites.includes(id);
	}

	toggleFavorite(id: string): void {
		this.favorites = this.isFavorite(id)
			? this.favorites.filter((item) => item !== id)
			: [...this.favorites, id];
	}
}

export function getShellState(): ShellState {
	const shell = getContext<ShellState | undefined>(SHELL_CONTEXT);

	if (shell === undefined)
		throw new Error('ShellState not found: render inside the (protected) layout.');

	return shell;
}
