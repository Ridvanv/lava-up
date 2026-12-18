import type {
	EpicResponse,
	GroupMemberResponse,
	StatusResponse,
	TagResponse
} from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

/** What the create dialog offers for one list: its statuses, people and epics, and the space's tags. */
export class CreateOptions {
	statuses = $state<StatusResponse[]>([]);
	members = $state<GroupMemberResponse[]>([]);
	epics = $state<EpicResponse[]>([]);
	tags = $state<TagResponse[]>([]);
	loading = $state(false);
	failed = $state<string | null>(null);
	#app: AppProviderClass;
	/** The newest load; an older answer (the list changed meanwhile) is dropped. */
	#ticket = 0;

	constructor(app: AppProviderClass) {
		this.#app = app;
	}

	async load(listId: string, workspaceId: string): Promise<void> {
		const ticket = ++this.#ticket;

		this.loading = true;
		this.failed = null;
		try {
			const [statuses, members, epics, tags] = await Promise.all([
				this.#app.api.statuses.list(listId),
				this.#app.api.groups.listGroupsMembers(listId, { limit: 100 }),
				this.#app.api.epics.list(listId, { limit: 100 }),
				this.#app.api.tags.list(workspaceId)
			]);

			if (ticket !== this.#ticket) return;
			this.statuses = statuses.items
				.filter((status) => status.archived_at === null)
				.sort((left, right) => left.position - right.position);
			this.members = members.items
				.filter((member) => member.status === 'active')
				.sort((left, right) => left.display_name.localeCompare(right.display_name));
			this.epics = epics.items.filter((epic) => epic.archived_at === null);
			this.tags = [...tags.items].sort((left, right) => left.name.localeCompare(right.name));
		} catch {
			if (ticket === this.#ticket) this.failed = 'Could not load this list’s options.';
		} finally {
			if (ticket === this.#ticket) this.loading = false;
		}
	}
}
