import { describe, expect, it } from 'vitest';
import { inSection, projectDocs, spaceSections, visibleSections } from './docs-hub';

const doc = (group: string | null, sprint: string | null, folder: string | null) => ({
	group_id: group,
	sprint_id: sprint,
	folder_id: folder
});

describe('docs pages', () => {
	const sections = spaceSections('Acme', [{ id: 'gtm', name: 'Go to market' }]);
	const [space, folder] = sections;

	it('lists the space, then its folders, and filters to one', () => {
		expect(sections.map((section) => section.name)).toEqual(['Acme', 'Go to market']);
		expect(visibleSections(sections, 'gtm').map((section) => section.name)).toEqual([
			'Go to market'
		]);
		expect(visibleSections(sections, 'space').map((section) => section.name)).toEqual(['Acme']);
	});

	it("keeps project docs off the space's page", () => {
		expect(space && inSection(doc(null, null, null), space)).toBe(true);
		expect(space && inSection(doc('app', null, null), space)).toBe(false);
		expect(folder && inSection(doc(null, null, 'gtm'), folder)).toBe(true);
	});

	it("splits a project's docs into its own and each sprint's", () => {
		const docs = [doc('app', null, null), doc('app', 's1', null), doc('web', null, null)];

		expect(projectDocs(docs, 'app', null)).toHaveLength(1);
		expect(projectDocs(docs, 'app', 's1')).toHaveLength(1);
		expect(projectDocs(docs, 'app', 's2')).toHaveLength(0);
	});
});
