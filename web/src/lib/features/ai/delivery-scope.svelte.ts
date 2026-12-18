import type { StatusResponse } from '@lavaup/sdk/rest';
import type { ShellState } from '#lib/components/layout/shell-state.svelte.js';
import { describeApiError } from '#lib/features/sprints/describe-error.js';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';
import { defaultStatusIds, listsOf, projectsOf } from './ai-options';

/** What the delivery document covers: space → project → list → sprints/backlog, and statuses. */
export class DeliveryScope {
	spaceId = $state<string | null>(null);
	/** A folder id, or `null` for the lists outside any folder. */
	projectId = $state<string | null>(null);
	listId = $state<string | null>(null);
	sprintIds = $state<string[]>([]);
	backlog = $state(false);
	statuses = $state<StatusResponse[]>([]);
	statusIds = $state<string[]>([]);
	statusError = $state<string | null>(null);
	#ticket = 0;

	constructor(
		private readonly shell: ShellState,
		private readonly app: AppProviderClass
	) {}

	get spaces(): ShellState['spaces'] {
		return this.shell.spaces;
	}
	readonly space = $derived(this.spaces.find((space) => space.id === this.spaceId) ?? null);
	readonly projects = $derived(projectsOf(this.space));
	readonly lists = $derived(listsOf(this.space, this.projectId));
	readonly list = $derived(this.lists.find((list) => list.id === this.listId) ?? null);
	readonly sprints = $derived(this.list?.sprints ?? []);
	readonly ready = $derived(
		this.list !== null && (this.sprintIds.length > 0 || this.backlog) && this.statusIds.length > 0
	);

	pickSpace(id: string): void {
		this.spaceId = id;
		const first = projectsOf(this.space)[0];

		this.pickProject(first === undefined ? null : first.id);
	}

	pickProject(id: string | null): void {
		this.projectId = id;
		const first = listsOf(this.space, id)[0];

		void this.pickList(first?.id ?? null);
	}

	async pickList(id: string | null): Promise<void> {
		this.listId = id;
		const sprints = this.list?.sprints ?? [];
		const preferred =
			sprints.find((sprint) => sprint.status === 'active') ??
			sprints.findLast((sprint) => sprint.status === 'completed');

		this.sprintIds = preferred === undefined ? [] : [preferred.id];
		this.backlog = sprints.length === 0;
		[this.statuses, this.statusIds, this.statusError] = [[], [], null];
		if (id === null) return;
		const ticket = ++this.#ticket;

		try {
			const page = await this.app.api.statuses.list(id);

			if (ticket !== this.#ticket) return;
			this.statuses = page.items
				.filter((status) => status.archived_at === null)
				.sort((left, right) => left.position - right.position);
			this.statusIds = defaultStatusIds(this.statuses);
		} catch (error) {
			if (ticket === this.#ticket)
				this.statusError = describeApiError(error, 'Could not load statuses.');
		}
	}

	toggleSprint(id: string): void {
		this.sprintIds = this.sprintIds.includes(id)
			? this.sprintIds.filter((sprint) => sprint !== id)
			: [...this.sprintIds, id];
	}

	toggleStatus(id: string): void {
		this.statusIds = this.statusIds.includes(id)
			? this.statusIds.filter((status) => status !== id)
			: [...this.statusIds, id];
	}

	/** Starts at the space, project and list the user is looking at, if any. */
	start(listId: string | null): void {
		for (const space of this.spaces) {
			const folder = space.folders.find((item) => item.lists.some((list) => list.id === listId));

			if (folder !== undefined || space.lists.some((list) => list.id === listId)) {
				this.spaceId = space.id;
				this.projectId = folder?.id ?? null;
				void this.pickList(listId);

				return;
			}
		}
		const first = this.spaces.find((space) => !space.isTeam) ?? this.spaces[0];

		if (first !== undefined) this.pickSpace(first.id);
	}
}
