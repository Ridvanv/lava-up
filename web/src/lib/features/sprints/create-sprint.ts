import { addDays } from './calendar/month-grid';

/** Mirrors the backend limits (sprints/values.rs): one-line name up to 100 characters, goal up to 2,000. */
export const MAX_SPRINT_NAME = 100;

export const MAX_SPRINT_GOAL = 2_000;

/** A new sprint lasts two weeks by default (both dates included). */
const DEFAULT_LENGTH_DAYS = 13;

export type SprintDraft = {
	name: string;
	goal: string;
	startDate: string;
	endDate: string;
	leadId: string;
};

export type SprintDraftErrors = Partial<Record<keyof SprintDraft, string>>;

export function defaultSprintDates(today: string): Pick<SprintDraft, 'startDate' | 'endDate'> {
	return { startDate: today, endDate: addDays(today, DEFAULT_LENGTH_DAYS) };
}

/** Client-side checks for the create dialog; the backend stays the authority and reports anything missed. */
export function validateSprintDraft(draft: SprintDraft): SprintDraftErrors {
	const errors: SprintDraftErrors = {};
	const name = draft.name.trim();

	if (name === '') errors.name = 'Give the sprint a name.';
	else if (name.length > MAX_SPRINT_NAME)
		errors.name = `Keep the name under ${String(MAX_SPRINT_NAME + 1)} characters.`;
	if (draft.goal.length > MAX_SPRINT_GOAL)
		errors.goal = `Keep the goal under ${String(MAX_SPRINT_GOAL + 1)} characters.`;
	if (draft.startDate === '') errors.startDate = 'Pick a start date.';
	if (draft.endDate === '') errors.endDate = 'Pick an end date.';
	else if (draft.startDate !== '' && draft.endDate < draft.startDate)
		errors.endDate = 'The end date is before the start date.';
	if (draft.leadId === '') errors.leadId = 'Pick a lead from the list members.';

	return errors;
}
