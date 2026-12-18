import { z } from 'zod';

/** The only estimates the sprint and backlog point pickers offer. */
export const sprintPointSchema = z.literal([1, 2, 3, 5, 8, 13]);

export type SprintPoint = z.infer<typeof sprintPointSchema>;

export type SprintPointSelection = SprintPoint | null;

export const SPRINT_POINTS: readonly SprintPoint[] = [...sprintPointSchema.values];

/** `undefined` when a stored estimate is outside the fixed scale. */
export function sprintPointSelection(value: number | null): SprintPointSelection | undefined {
	const parsed = sprintPointSchema.safeParse(value);

	if (parsed.success) return parsed.data;

	return value === null ? null : undefined;
}

/** The part of a task the rolled-up points need (its own estimate and its subtasks' points). */
type Estimated = { readonly story_points: number | null; readonly subtask_points: number };

/**
 * ClickUp's sprint points on a parent: its own estimate plus every subtask's (at any depth).
 * `null` when neither the task nor its subtasks are estimated. The own estimate stays editable.
 */
export function totalPoints(task: Estimated): number | null {
	if (task.story_points === null && task.subtask_points === 0) return null;

	return (task.story_points ?? 0) + task.subtask_points;
}
