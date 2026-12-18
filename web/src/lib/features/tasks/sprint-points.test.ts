import { describe, expect, it } from 'vitest';
import {
	SPRINT_POINTS,
	sprintPointSchema,
	sprintPointSelection,
	totalPoints
} from './sprint-points.js';

describe('sprint points', () => {
	it('offers only 1, 2, 3, 5, 8 and 13', () => {
		expect(SPRINT_POINTS).toEqual([1, 2, 3, 5, 8, 13]);
		expect(sprintPointSchema.safeParse(21).success).toBe(false);
	});

	it('maps a stored estimate to a strict selection', () => {
		expect(sprintPointSelection(null)).toBe(null);
		expect(sprintPointSelection(8)).toBe(8);
		expect(sprintPointSelection(21)).toBe(undefined);
	});
});

describe('totalPoints', () => {
	it('adds the subtasks’ points to the task’s own', () => {
		expect(totalPoints({ story_points: 1, subtask_points: 12 })).toBe(13);
		expect(totalPoints({ story_points: null, subtask_points: 5 })).toBe(5);
		expect(totalPoints({ story_points: 3, subtask_points: 0 })).toBe(3);
		expect(totalPoints({ story_points: null, subtask_points: 0 })).toBeNull();
	});
});
