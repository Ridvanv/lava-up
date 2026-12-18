import type { Mention } from '@lavaup/sdk/rest';
import { resolve } from '$app/paths';

/** The app page a task, sprint, doc or list mention opens; `null` for people and outside links. */
export function mentionHref(
	mention: Pick<Mention, 'kind' | 'ref'> & { workspace_id?: string | null }
): string | null {
	const space = mention.workspace_id ?? null;

	switch (mention.kind) {
		case 'task':
			return resolve('/(protected)/tasks/[taskId]', { taskId: mention.ref });
		case 'sprint':
			return resolve('/(protected)/sprints/[sprintId]', { sprintId: mention.ref });
		case 'doc':
			return space === null
				? null
				: resolve('/(protected)/spaces/[spaceId]/docs/[docId]', {
						spaceId: space,
						docId: mention.ref
					});
		case 'list':
			return space === null
				? null
				: resolve('/(protected)/spaces/[spaceId]/lists/[listId]/overview', {
						spaceId: space,
						listId: mention.ref
					});
		default:
			return null;
	}
}
