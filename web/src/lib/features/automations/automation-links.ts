import { resolve } from '$app/paths';
import type { TemplateId } from '#lib/features/tasks/automation-draft.js';

/** The space's automation manager. */
export function automationsHref(spaceId: string): string {
	return resolve('/(protected)/spaces/[spaceId]/automations', { spaceId });
}

/** The full-page builder, optionally for one list (and sprint) and filled from a template. */
export function newAutomationHref(
	spaceId: string,
	options: {
		listId?: string | null;
		template?: TemplateId | null;
		sprintId?: string | null;
		/** One ticket of that sprint, with its key for the name. */
		task?: { readonly id: string; readonly key: string } | null;
	} = {}
): string {
	const query = new URLSearchParams();

	if (options.listId !== undefined && options.listId !== null) query.set('list', options.listId);
	if (options.template !== undefined && options.template !== null)
		query.set('template', options.template);
	if (options.sprintId !== undefined && options.sprintId !== null)
		query.set('sprint', options.sprintId);
	if (options.task !== undefined && options.task !== null) {
		query.set('task', options.task.id);
		query.set('key', options.task.key);
	}
	const search = query.toString();
	const base = resolve('/(protected)/spaces/[spaceId]/automations/new', { spaceId });

	return search === '' ? base : `${base}?${search}`;
}

/** One automation's page: edit it and see its runs. */
export function automationHref(spaceId: string, automationId: string): string {
	return resolve('/(protected)/spaces/[spaceId]/automations/[automationId]', {
		spaceId,
		automationId
	});
}
