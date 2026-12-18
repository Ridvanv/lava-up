import type { SprintStatus } from '@lavaup/sdk/rest';
import { addDays } from '#lib/features/sprints/calendar/month-grid.js';
import type { SpaceNode } from '#lib/features/sprints/space-tree.js';

/**
 * Turning planning work into sprints: prep work (no sprint yet) is planned into a project (a list
 * of one of the spaces) as a sprint that is planned but not started.
 */

/** The checklist a new sprint gets while it is in prep; every step can be edited or removed. */
export const PREP_STEPS: readonly string[] = [
	'Scope agreed with the client',
	'Estimate and price approved',
	'Designs ready',
	'Stories written and refined',
	'Team and lead available',
	'Kick-off planned'
];

export type ProjectOption = {
	readonly id: string;
	readonly name: string;
	readonly spaceId: string;
	readonly spaceName: string;
	/** `Space › Folder` or `Space`. */
	readonly where: string;
};

/** Every project (list) of the spaces, by space and folder; the team space has none. */
export function projectOptions(spaces: readonly SpaceNode[]): ProjectOption[] {
	return spaces
		.filter((space) => !space.isTeam)
		.flatMap((space) => [
			...space.lists.map((list) => ({
				id: list.id,
				name: list.name,
				spaceId: space.id,
				spaceName: space.name,
				where: space.name
			})),
			...space.folders.flatMap((folder) =>
				folder.lists.map((list) => ({
					id: list.id,
					name: list.name,
					spaceId: space.id,
					spaceName: space.name,
					where: `${space.name} › ${folder.name}`
				}))
			)
		]);
}

/** Every list key of a space (keys are unique per space), for a new project's key. */
export function spaceKeys(space: SpaceNode): string[] {
	return [...space.lists, ...space.folders.flatMap((folder) => folder.lists)].map(
		(list) => list.key
	);
}

/**
 * Two-week dates for a sprint planned in `month` (`YYYY-MM-01`): from the month's first Monday,
 * or from today when that has passed (or there is no month).
 */
export function sprintDatesFor(
	month: string | null,
	today: string
): { startDate: string; endDate: string } {
	let start = today;

	if (month !== null) {
		const weekday = new Date(`${month}T00:00:00Z`).getUTCDay();
		const monday = addDays(month, (8 - weekday) % 7);

		if (monday > today) start = monday;
	}

	return { startDate: start, endDate: addDays(start, 13) };
}

export const SPRINT_STAGE_LABELS: Readonly<Record<SprintStatus | 'prep', string>> = {
	prep: 'Prep',
	planned: 'Planned',
	active: 'Active',
	completed: 'Completed'
};

/** Stage pill colours (design tokens). */
export const SPRINT_STAGE_TONES: Readonly<Record<SprintStatus | 'prep', string>> = {
	prep: 'var(--color-warn)',
	planned: 'var(--color-info)',
	active: 'var(--color-lava2)',
	completed: 'var(--color-ok)'
};
