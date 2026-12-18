import type { PrepListResponse } from '@lavaup/sdk/rest';
import { PREP_STEPS } from './plan-sprint';

/**
 * Prep lists: named checklists a new sprint starts its prep with ("Client sprint", "Internal
 * sprint"). A project can have one as its default, so its sprints start with that list.
 */

/** Used when the workspace has no prep lists yet. */
export const FALLBACK_PREP: Pick<PrepListResponse, 'id' | 'name' | 'steps'> = {
	id: '',
	name: 'Standard sprint',
	steps: [...PREP_STEPS]
};

/**
 * The list a sprint for `projectId` starts with: the project's default, else a general list (one
 * that is no project's default), else the first list.
 */
export function prepListFor(
	lists: readonly PrepListResponse[],
	projectId: string | null
): PrepListResponse | null {
	const own =
		projectId === null ? undefined : lists.find((list) => list.project_ids.includes(projectId));

	return own ?? lists.find((list) => list.project_ids.length === 0) ?? lists[0] ?? null;
}

/** The default prep list of a project, if it has one. */
export function defaultPrepList(
	lists: readonly PrepListResponse[],
	projectId: string
): PrepListResponse | null {
	return lists.find((list) => list.project_ids.includes(projectId)) ?? null;
}

/** The steps from a textarea, one per line, without blank lines. */
export function stepsFromText(text: string): string[] {
	return text
		.split('\n')
		.map((line) => line.trim())
		.filter((line) => line !== '');
}
