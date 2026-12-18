/** What an in-app link in a doc points at; drawn as a chip with that kind's icon. */
export type DocRefKind = 'task' | 'sprint' | 'doc' | 'list';

const PATHS: readonly (readonly [RegExp, DocRefKind])[] = [
	[/^\/tasks\/[^/]+\/?$/, 'task'],
	[/^\/sprints\/[^/]+\/?$/, 'sprint'],
	[/^\/spaces\/[^/]+\/docs\/[^/]+(?:\/.*)?$/, 'doc'],
	[/^\/spaces\/[^/]+\/lists\/[^/]+(?:\/.*)?$/, 'list']
];

/**
 * The kind of app page `href` opens, when it is a link into this app (`origin`) that a mention
 * inserted; `null` for any other link. Docs store mentions of tasks, sprints, docs and lists as
 * ordinary links (the co-editing server allows only http(s) links), so the address is all there is.
 */
export function docRefKind(href: string, origin: string): DocRefKind | null {
	let url: URL;

	try {
		url = new URL(href);
	} catch {
		return null;
	}
	if (url.origin !== origin) return null;

	return PATHS.find(([pattern]) => pattern.test(url.pathname))?.[1] ?? null;
}

/** The in-app path of a chip's link, for client-side navigation. */
export function docRefPath(href: string): string {
	const url = new URL(href);

	return `${url.pathname}${url.search}${url.hash}`;
}
