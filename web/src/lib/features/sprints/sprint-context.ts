import { getContext, setContext } from 'svelte';
import type { SprintResponse, StatusResponse } from '@lavaup/sdk/rest';
import type { SprintTasksState } from './sprint-tasks.svelte';
import type { SprintViewState } from './sprint-view-state.svelte';

const SPRINT_CONTEXT = Symbol('sprintContext');

/** What every sprint view shares; set by the sprint layout, read by the view pages. */
export type SprintContext = {
	readonly tasks: SprintTasksState;
	readonly view: SprintViewState;
	readonly sprint: SprintResponse;
	readonly statuses: readonly StatusResponse[];
	readonly today: string;
	readonly openAddTask: () => void;
};

export function setSprintContext(context: SprintContext): void {
	setContext(SPRINT_CONTEXT, context);
}

export function getSprintContext(): SprintContext {
	const context = getContext<SprintContext | undefined>(SPRINT_CONTEXT);

	if (context === undefined)
		throw new Error('Sprint context not found: render inside the sprint layout.');

	return context;
}
