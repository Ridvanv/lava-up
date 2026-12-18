import { getContext, setContext } from 'svelte';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { toast } from 'svelte-sonner';
import type { LavaUpClient } from '@lavaup/sdk';
import type { LiveEventMap } from '@lavaup/sdk/live';
import type { NotificationResponse } from '@lavaup/sdk/rest';
import { describeNotification, nowIso, unique } from './notification-format';

type Client = Pick<LavaUpClient, 'api' | 'live'>;

const PAGE_SIZE = 30;
/** Several events in a burst (a replay after reconnecting) cause one re-fetch. */
const REFRESH_DEBOUNCE_MS = 150;

/**
 * The signed-in user's notifications (bell + inbox). REST is the source of truth;
 * the live `Watch` stream only says "something new": every `notification` event re-fetches the
 * first page and the unread count, and toasts the event. A reconnect or `resync` re-fetches too,
 * so a missed event never leaves the list or the badge stale.
 */
export class NotificationCenter {
	items = $state<NotificationResponse[]>([]);
	unread = $state(0);
	/** Cursor of the next older page; `null` once everything is loaded. */
	next = $state<string | null>(null);
	loaded = $state(false);
	failed = $state(false);
	loadingMore = $state(false);

	readonly #client: Client;
	readonly #navigate: (href: string) => unknown;
	readonly #names = new SvelteMap<string, string>();
	readonly #membersLoaded = new SvelteSet<string>();
	readonly #sprintNames = new SvelteMap<string, string>();
	#cleanup: (() => void)[] = [];
	#refreshTimer: ReturnType<typeof setTimeout> | undefined;
	#wasOpen = false;

	constructor(client: Client, navigate: (href: string) => unknown) {
		this.#client = client;
		this.#navigate = navigate;
	}

	/** Opens the live stream (idempotent in the SDK) and loads the first page. Browser only. */
	start(): void {
		const events = this.#client.live.events;

		this.#cleanup = [
			events.on('notification', (event) => this.#onLive(event)),
			events.on('resync', () => this.#scheduleRefresh()),
			events.onStatus((status) => {
				// The first open needs nothing (the initial load runs below); every later one is a
				// reconnect after which REST may know more than the stream replayed.
				if (status === 'open' && this.#wasOpen) this.#scheduleRefresh();
				if (status === 'open') this.#wasOpen = true;
			})
		];
		events.start();
		void this.refresh();
	}

	stop(): void {
		clearTimeout(this.#refreshTimer);
		for (const off of this.#cleanup) off();
		this.#cleanup = [];
	}

	/** Re-reads the newest page and the count; older pages already loaded stay below it. */
	async refresh(): Promise<void> {
		try {
			const [page, count] = await Promise.all([
				this.#client.api.notifications.list({ limit: PAGE_SIZE }),
				this.#client.api.notifications.unreadCount()
			]);
			const fresh = page.items;
			const last = fresh.at(-1);
			const loadedOlder = this.items.length > PAGE_SIZE || this.next !== page.next_cursor;
			// UUIDv7 ids sort by creation time, so "older than the page" is a string comparison.
			const older =
				last === undefined || page.next_cursor === null
					? []
					: this.items.filter((item) => item.id < last.id);

			this.items = [...fresh, ...older];
			if (!loadedOlder || older.length === 0) this.next = page.next_cursor;
			this.unread = count.unread;
			this.failed = false;
		} catch {
			this.failed = !this.loaded;
		} finally {
			this.loaded = true;
		}
		void this.#loadNames(this.items);
	}

	async loadMore(): Promise<void> {
		if (this.next === null || this.loadingMore) return;
		this.loadingMore = true;
		try {
			const page = await this.#client.api.notifications.list({
				limit: PAGE_SIZE,
				cursor: this.next
			});
			const known = this.items.map((item) => item.id);

			this.items = [...this.items, ...page.items.filter((item) => !known.includes(item.id))];
			this.next = page.next_cursor;
			void this.#loadNames(page.items);
		} catch {
			toast.error('Could not load older notifications.');
		} finally {
			this.loadingMore = false;
		}
	}

	async markRead(id: string): Promise<void> {
		const item = this.items.find((entry) => entry.id === id);

		if (item === undefined || item.read_at !== null) return;
		this.#setRead([id], nowIso());
		this.unread = Math.max(0, this.unread - 1);
		try {
			await this.#client.api.notifications.markRead(id);
		} catch {
			this.#setRead([id], null);
			this.unread += 1;
			toast.error('Could not mark the notification read.');
		}
	}

	async markAllRead(): Promise<void> {
		const unreadIds = this.items.filter((item) => item.read_at === null).map((item) => item.id);
		const before = this.unread;

		if (before === 0 && unreadIds.length === 0) return;
		this.#setRead(unreadIds, nowIso());
		this.unread = 0;
		try {
			await this.#client.api.notifications.markAllRead();
		} catch {
			this.#setRead(unreadIds, null);
			this.unread = before;
			toast.error('Could not mark notifications read.');
		}
	}

	/** Marks it read and goes to what it is about (task, sprint or doc page). */
	async open(item: NotificationResponse): Promise<void> {
		void this.markRead(item.id);
		const href = await this.href(item);

		if (href !== null) await this.#navigate(href);
	}

	/** Where a notification leads; `null` for one with no page of its own (a checklist item). */
	async href(item: Pick<NotificationResponse, 'resource_type' | 'resource_id' | 'workspace_id'>) {
		switch (item.resource_type) {
			case 'task':
				return `/tasks/${item.resource_id}`;
			case 'sprint':
				return `/sprints/${item.resource_id}`;
			case 'page':
				try {
					const page = await this.#client.api.docs.getPages(item.resource_id);

					return `/spaces/${item.workspace_id}/docs/${page.doc_id}?page=${page.id}`;
				} catch {
					toast.error('That page is no longer available.');

					return null;
				}
			default:
				return null;
		}
	}

	/** The actor's display name, once their workspace's members are loaded. */
	actorName(actorId: string | null): string | null {
		return actorId === null ? null : (this.#names.get(actorId) ?? null);
	}

	/** Sprint notifications only say "Sprint started": the sprint's name, once loaded. */
	sprintName(sprintId: string): string | null {
		return this.#sprintNames.get(sprintId) ?? null;
	}

	#setRead(ids: readonly string[], readAt: string | null): void {
		this.items = this.items.map((item) =>
			ids.includes(item.id) ? { ...item, read_at: readAt } : item
		);
	}

	#scheduleRefresh(): void {
		clearTimeout(this.#refreshTimer);
		this.#refreshTimer = setTimeout(() => void this.refresh(), REFRESH_DEBOUNCE_MS);
	}

	#onLive(event: LiveEventMap['notification']): void {
		const value = event.payload;
		const { action, subject } = describeNotification({
			kind: KIND_BY_RPC[value.kind] ?? 'task_assigned',
			title: value.title
		});

		this.#scheduleRefresh();
		toast(subject ?? value.title, {
			id: value.id,
			description:
				value.body !== ''
					? value.body
					: value.actorId !== undefined && this.actorName(value.actorId) !== null
						? `${this.actorName(value.actorId)} ${action}`
						: capitalize(action),
			action: {
				label: 'Open',
				onClick: () => {
					const item = this.items.find((entry) => entry.id === value.id);

					if (item !== undefined) void this.open(item);
					else if (value.taskId !== undefined) void this.#navigate(`/tasks/${value.taskId}`);
					else if (value.sprintId !== undefined) void this.#navigate(`/sprints/${value.sprintId}`);
				}
			}
		});
	}

	async #loadNames(items: readonly NotificationResponse[]): Promise<void> {
		const workspaces = unique(
			items
				.filter((item) => typeof item.actor_id === 'string' && !this.#names.has(item.actor_id))
				.map((item) => item.workspace_id)
				.filter((id) => !this.#membersLoaded.has(id))
		);
		const sprints = unique(
			items
				.filter((item) => item.resource_type === 'sprint')
				.map((item) => item.resource_id)
				.filter((id) => !this.#sprintNames.has(id))
		);

		await Promise.all([
			...workspaces.map(async (workspaceId) => {
				this.#membersLoaded.add(workspaceId);
				try {
					const members = await this.#client.api.workspaces.listWorkspacesMembers(workspaceId, {
						limit: 100
					});

					for (const member of members.items) this.#names.set(member.user_id, member.display_name);
				} catch {
					// Names are a nicety: the row still reads without one.
				}
			}),
			...sprints.map(async (sprintId) => {
				this.#sprintNames.set(sprintId, '');
				try {
					this.#sprintNames.set(sprintId, (await this.#client.api.sprints.get(sprintId)).name);
				} catch {
					// A sprint the viewer can no longer see keeps the plain title.
				}
			})
		]);
	}
}

/** The `.proto` enum values (`NotificationKind.rpc_value` in the backend) as REST kinds. */
const KIND_BY_RPC: Readonly<Record<number, NotificationResponse['kind']>> = {
	1: 'task_assigned',
	2: 'task_status_changed',
	3: 'comment_created',
	4: 'mention_created',
	5: 'sprint_started',
	6: 'sprint_completed',
	7: 'checklist_item_assigned',
	8: 'recurring_occurrence_created',
	9: 'timer_reminder',
	10: 'automation_triggered'
};

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

const KEY = Symbol('notificationCenter');

export function setNotificationCenter(center: NotificationCenter): NotificationCenter {
	return setContext(KEY, center);
}

export function getNotificationCenter(): NotificationCenter {
	const center = getContext<NotificationCenter | undefined>(KEY);

	if (center === undefined)
		throw new Error('NotificationCenter not found: place it inside AppShell.');

	return center;
}
