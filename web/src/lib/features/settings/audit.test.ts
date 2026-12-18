import { describe, expect, it } from 'vitest';
import { actionLabel, categoryOf, detailSummary, groupedActions } from './audit';

describe('audit helpers', () => {
	it('labels actions', () => {
		expect(actionLabel('github_branch_created')).toBe('GitHub branch created');
		expect(actionLabel('onedrive_backup_failed')).toBe('OneDrive backup failed');
		expect(actionLabel('two_factor_reset')).toBe('Two-factor reset');
		expect(actionLabel('user_invited')).toBe('User invited');
	});

	it('groups actions by category', () => {
		expect(categoryOf('user_invited')).toBe('people');
		expect(categoryOf('two_factor_reset')).toBe('security');
		expect(categoryOf('integration_settings_updated')).toBe('integrations');
		expect(categoryOf('workspace_profile_updated')).toBe('integrations');
		expect(categoryOf('workspace_member_added')).toBe('people');
		expect(categoryOf('workspace_archived')).toBe('spaces');
		expect(categoryOf('template_created')).toBe('other');
		expect(
			groupedActions(['user_invited', 'share_link_created']).map((group) => group.category)
		).toEqual(['people', 'sharing']);
	});

	it('summarises scalar details', () => {
		expect(detailSummary({ role: 'admin', task_id: 'x', nested: { a: 1 }, ok: true })).toBe(
			'role: admin · ok: true'
		);
	});
});
