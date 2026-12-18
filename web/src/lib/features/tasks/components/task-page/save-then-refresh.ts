import { refreshAll } from '$app/navigation';
import { toast } from 'svelte-sonner';
import { describeApiError } from '#lib/features/sprints/describe-error.js';

/**
 * Runs one task-page change, then reloads the page data so every section and the history show it.
 * A failure becomes one toast. Returns whether the change was saved.
 */
export async function saveThenRefresh(
	work: () => Promise<unknown>,
	failure: string
): Promise<boolean> {
	try {
		await work();
	} catch (problem) {
		toast.error(describeApiError(problem, failure));

		return false;
	}
	await refreshAll();

	return true;
}
