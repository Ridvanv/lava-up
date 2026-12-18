import type { GitHubRefType } from '@lavaup/sdk/rest';

/** A GitHub link, split into the fields the backend stores (integrations/github: `normalize_repo_ref`). */
export type ParsedGitHubLink = {
	readonly repoOwner: string;
	readonly repoName: string;
	readonly refType: GitHubRefType;
	readonly refName: string;
	readonly refUrl: string;
};

const OWNER = /^[A-Za-z0-9_-]{1,100}$/;
const REPO = /^[A-Za-z0-9_.-]{1,100}$/;
const COMMIT = /^[0-9a-f]{7,40}$/i;

/**
 * Reads a pasted link to a GitHub branch (`/tree/<name>`), pull request (`/pull/<number>`) or commit
 * (`/commit/<sha>`). Returns null for anything else, so the form can say what to paste.
 */
export function parseGitHubLink(raw: string): ParsedGitHubLink | null {
	let url: URL;

	try {
		url = new URL(raw.trim());
	} catch {
		return null;
	}
	if (url.protocol !== 'https:' || url.hostname !== 'github.com') return null;

	const [owner = '', repo = '', kind = '', ...rest] = url.pathname
		.split('/')
		.filter((part) => part !== '');
	const target = rest.map((part) => decodeURIComponent(part)).join('/');

	if (!OWNER.test(owner) || !REPO.test(repo) || target === '') return null;

	const base = { repoOwner: owner, repoName: repo, refUrl: url.toString() };

	if (kind === 'tree') return { ...base, refType: 'branch', refName: target };
	if (kind === 'pull' && /^[0-9]+$/.test(target))
		return { ...base, refType: 'pull_request', refName: `#${target}` };
	if (kind === 'commit' && COMMIT.test(target))
		return { ...base, refType: 'commit', refName: target };

	return null;
}
