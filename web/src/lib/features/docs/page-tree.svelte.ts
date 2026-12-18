import { paginate } from '@lavaup/sdk';
import type { PageRowResponse } from '@lavaup/sdk/rest';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

/** Pages nest at most five levels (depth 0 to 4), like the backend. */
export const MAX_PAGE_DEPTH = 4;

/** Key of the top level in `children`. */
const TOP = 'top';

/**
 * A doc's page tree for the left panel (ClickUp's "Pages"): children are loaded per parent on first
 * expand, so a large doc opens fast. Creating, renaming and archiving update the tree in place.
 */
export class PageTree {
	/** Children per parent page id (`top` for the top level), in sibling order. */
	children = $state<Record<string, PageRowResponse[]>>({});
	expanded = $state<string[]>([]);
	readonly #app: AppProviderClass;
	readonly #docId: string;

	constructor(app: AppProviderClass, docId: string, top: readonly PageRowResponse[]) {
		this.#app = app;
		this.#docId = docId;
		this.children = { [TOP]: [...top] };
	}

	get top(): PageRowResponse[] {
		return this.children[TOP] ?? [];
	}

	childrenOf(pageId: string): PageRowResponse[] {
		return this.children[pageId] ?? [];
	}

	isExpanded(pageId: string): boolean {
		return this.expanded.includes(pageId);
	}

	async toggle(page: PageRowResponse): Promise<void> {
		if (this.isExpanded(page.id)) {
			this.expanded = this.expanded.filter((id) => id !== page.id);

			return;
		}
		await this.expand(page.id);
	}

	async expand(pageId: string): Promise<void> {
		if (!this.isExpanded(pageId)) this.expanded = [...this.expanded, pageId];
		if (this.children[pageId] === undefined) await this.#load(pageId);
	}

	/** Opens every ancestor of a page, so the open page shows in the tree. */
	async reveal(ancestors: readonly string[]): Promise<void> {
		for (const id of ancestors) await this.expand(id);
	}

	async #load(parentId: string): Promise<void> {
		const rows: PageRowResponse[] = [];
		const pages = paginate((cursor) =>
			this.#app.api.docs.children(this.#docId, {
				parent_page_id: parentId,
				limit: 100,
				...(cursor === undefined ? {} : { cursor })
			})
		);

		for await (const row of pages) rows.push(row);
		this.children = { ...this.children, [parentId]: rows };
	}

	/** A new page at the end of its parent's pages (or of the top level). */
	async create(parentId: string | null, title = 'Untitled'): Promise<PageRowResponse> {
		const page = await this.#app.api.docs.createDocsPages(this.#docId, {
			title,
			body: '',
			parent_page_id: parentId
		});
		const row: PageRowResponse = {
			id: page.id,
			doc_id: page.doc_id,
			parent_page_id: page.parent_page_id,
			depth: page.depth,
			position: page.position,
			title: page.title,
			version: page.version,
			child_count: 0,
			updated_at: page.updated_at,
			archived: false
		};
		const key = parentId ?? TOP;

		this.children = { ...this.children, [key]: [...(this.children[key] ?? []), row] };
		if (parentId !== null) {
			this.#patch(parentId, (parent) => ({ ...parent, child_count: parent.child_count + 1 }));
			if (!this.isExpanded(parentId)) this.expanded = [...this.expanded, parentId];
		}

		return row;
	}

	/** Shows a saved title (and version) in the tree. */
	renamed(pageId: string, title: string, version: number): void {
		this.#patch(pageId, (page) => ({ ...page, title, version }));
	}

	async archive(page: PageRowResponse): Promise<void> {
		await this.#app.api.docs.archivePagesArchive(page.id);
		const parentId = page.parent_page_id ?? null;
		const key = parentId ?? TOP;

		this.children = {
			...this.children,
			[key]: (this.children[key] ?? []).filter((item) => item.id !== page.id)
		};
		if (parentId !== null)
			this.#patch(parentId, (parent) => ({
				...parent,
				child_count: Math.max(0, parent.child_count - 1)
			}));
	}

	/** The first page of the doc, for opening it. */
	first(): PageRowResponse | null {
		return this.top[0] ?? null;
	}

	#patch(pageId: string, change: (page: PageRowResponse) => PageRowResponse): void {
		this.children = Object.fromEntries(
			Object.entries(this.children).map(([key, rows]) => [
				key,
				rows.map((row) => (row.id === pageId ? change(row) : row))
			])
		);
	}
}
