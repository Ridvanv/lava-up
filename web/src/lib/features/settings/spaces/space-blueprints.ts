import { addDays } from '#lib/features/sprints/calendar/month-grid.js';
import { suggestListKey } from '#lib/features/lists/create-list.js';

export type BlueprintId = 'software' | 'marketing' | 'operations' | 'blank';

export type Blueprint = {
	readonly id: BlueprintId;
	readonly label: string;
	readonly description: string;
	/** Lists created in the space, in order. */
	readonly lists: readonly string[];
	/** A first two-week sprint in the first list. */
	readonly sprint: boolean;
};

/** Quick-start structures offered when an admin creates a space from Settings. */
export const BLUEPRINTS: readonly Blueprint[] = [
	{
		id: 'software',
		label: 'Software team',
		description: 'A product backlog with two-week sprints, plus a list for bugs.',
		lists: ['Product', 'Bugs'],
		sprint: true
	},
	{
		id: 'marketing',
		label: 'Marketing',
		description: 'Campaigns and a content calendar.',
		lists: ['Campaigns', 'Content'],
		sprint: false
	},
	{
		id: 'operations',
		label: 'Operations',
		description: 'Incoming requests and longer-running projects.',
		lists: ['Requests', 'Projects'],
		sprint: false
	},
	{
		id: 'blank',
		label: 'Blank',
		description: 'An empty space. Add lists from the sidebar.',
		lists: [],
		sprint: false
	}
];

export type PlannedList = { readonly name: string; readonly key: string };

/**
 * The lists to create, each with a key unique in the workspace. The space's name prefixes the
 * keys, so "Web" gives WP (Web Product) rather than a second "P".
 */
export function planLists(
	spaceName: string,
	blueprint: Blueprint,
	takenKeys: readonly string[]
): PlannedList[] {
	const taken = [...takenKeys];

	return blueprint.lists.map((list) => {
		const key = suggestListKey(`${spaceName} ${list}`, taken);

		taken.push(key);

		return { name: list, key };
	});
}

/** The first sprint starts on the next Monday (today if it is Monday) and lasts two weeks. */
export function firstSprintDates(today: string): { start: string; end: string } {
	const weekday = new Date(`${today}T00:00:00Z`).getUTCDay();
	const untilMonday = (8 - weekday) % 7;
	const start = addDays(today, untilMonday);

	return { start, end: addDays(start, 13) };
}
