import { describe, expect, it } from 'vitest';
import { parseGitHubLink } from './github-link';

describe('parseGitHubLink', () => {
	it('reads a branch link', () => {
		expect(parseGitHubLink('https://github.com/acme/web/tree/feature/login')).toMatchObject({
			repoOwner: 'acme',
			repoName: 'web',
			refType: 'branch',
			refName: 'feature/login'
		});
	});

	it('reads a pull request link as #number', () => {
		expect(parseGitHubLink('https://github.com/acme/web/pull/42')).toMatchObject({
			refType: 'pull_request',
			refName: '#42'
		});
	});

	it('reads a commit link', () => {
		expect(parseGitHubLink('https://github.com/acme/web/commit/a1b2c3d4')).toMatchObject({
			refType: 'commit',
			refName: 'a1b2c3d4'
		});
	});

	it('rejects anything that is not a GitHub branch, pull request or commit', () => {
		expect(parseGitHubLink('http://github.com/acme/web/pull/1')).toBeNull();
		expect(parseGitHubLink('https://example.com/acme/web/pull/1')).toBeNull();
		expect(parseGitHubLink('https://github.com/acme/web')).toBeNull();
		expect(parseGitHubLink('https://github.com/acme/web/pull/abc')).toBeNull();
		expect(parseGitHubLink('not a link')).toBeNull();
	});
});
