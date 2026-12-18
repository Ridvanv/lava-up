import { error } from '@sveltejs/kit';
import type { LayoutServerLoad } from './$types';

/**
 * Everything the automation pages of a space share: its lists, and per list the automations,
 * statuses (to name and pick them) and active members (to name and tag people), in parallel.
 */
export const load: LayoutServerLoad = async ({ locals, params, parent }) => {
	const api = locals.api.api;
	const { spaces } = await parent();
	const space = spaces.find((item) => item.id === params.spaceId);

	if (space === undefined) error(404, 'Space not found');
	const lists = [...space.lists, ...space.folders.flatMap((folder) => folder.lists)];
	const perList = await Promise.all(
		lists.map(async (list) => {
			const [automations, statuses, members] = await Promise.all([
				api.automations.list(list.id),
				api.statuses.list(list.id),
				api.groups.listGroupsMembers(list.id, { limit: 100 })
			]);

			return {
				listId: list.id,
				automations,
				statuses: statuses.items.filter((status) => status.archived_at === null),
				members: members.items
					.filter((member) => member.status === 'active')
					.sort((left, right) => left.display_name.localeCompare(right.display_name))
			};
		})
	);

	const automations = perList.flatMap((entry) => entry.automations);
	// Keys ("WEB-12") of the tickets rules are limited to, to name them in summaries.
	const ticketIds = [
		...new Set(
			automations.flatMap((automation) =>
				automation.conditions.flatMap((condition) =>
					condition.kind === 'task_in' ? condition.task_ids : []
				)
			)
		)
	].slice(0, 200);
	const tickets = await Promise.all(
		ticketIds.map(async (id) => {
			try {
				return [id, (await api.tasks.get(id)).key] as const;
			} catch {
				return null; // deleted or not visible: the summary says "1 ticket"
			}
		})
	);

	return {
		space,
		taskKeys: Object.fromEntries(tickets.filter((entry) => entry !== null)),
		lists,
		automations,
		statuses: Object.fromEntries(perList.map((entry) => [entry.listId, entry.statuses])),
		members: Object.fromEntries(perList.map((entry) => [entry.listId, entry.members]))
	};
};
