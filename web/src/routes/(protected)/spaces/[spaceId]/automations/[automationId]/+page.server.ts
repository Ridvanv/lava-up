import { error } from '@sveltejs/kit';
import { isApiError } from '@lavaup/sdk';
import type { PageServerLoad } from './$types';

/** One automation of the space, with its latest runs. */
export const load: PageServerLoad = async ({ locals, params, parent }) => {
	const { automations } = await parent();
	const automation = automations.find((item) => item.id === params.automationId);

	if (automation === undefined) error(404, 'Automation not found');
	try {
		const runs = await locals.api.api.automations.ofAutomation(automation.id, { limit: 100 });
		// Keys of the tickets it ran on, for "Runs per ticket".
		const ids = [...new Set(runs.items.map((run) => run.task_id))].slice(0, 50);
		const keys = await Promise.all(
			ids.map(async (id) => {
				try {
					return [id, (await locals.api.api.tasks.get(id)).key] as const;
				} catch {
					return null; // deleted or not visible
				}
			})
		);

		return {
			automation,
			runs: runs.items,
			runKeys: Object.fromEntries(keys.filter((entry) => entry !== null))
		};
	} catch (cause) {
		if (isApiError(cause, 'not_found') || isApiError(cause, 'forbidden'))
			error(404, 'Automation not found');
		throw cause;
	}
};
