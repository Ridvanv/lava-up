import type { AuditAction } from '@lavaup/sdk/rest';

const WORDS: Readonly<Record<string, string>> = {
	github: 'GitHub',
	onedrive: 'OneDrive',
	todo: 'To-do',
	two: 'Two-factor',
	factor: ''
};

/** "github_branch_created" → "GitHub branch created". */
export function actionLabel(action: string): string {
	const words = action
		.split('_')
		.map((word) => WORDS[word] ?? word)
		.filter((word) => word !== '');
	const sentence = words.join(' ');

	return sentence.charAt(0).toUpperCase() + sentence.slice(1);
}

export type AuditCategory = 'people' | 'security' | 'spaces' | 'sharing' | 'integrations' | 'other';

export const CATEGORY_LABELS: Readonly<Record<AuditCategory, string>> = {
	people: 'People',
	security: 'Security',
	spaces: 'Spaces & lists',
	sharing: 'Sharing',
	integrations: 'Settings & integrations',
	other: 'Other'
};

export function categoryOf(action: string): AuditCategory {
	if (/^(user_|workspace_member|group_member)/.test(action)) return 'people';
	if (/^(sessions_|password_|account_|refresh_|two_factor|recovery_)/.test(action))
		return 'security';
	if (/^(share_)/.test(action)) return 'sharing';
	if (/^(github_|onedrive_|integration_|workspace_profile)/.test(action)) return 'integrations';
	if (/^(workspace_|group_|task_list|field_|feature_)/.test(action)) return 'spaces';

	return 'other';
}

/** The action filter's options, grouped by category in a stable order. */
export function groupedActions(
	actions: readonly AuditAction[]
): { category: AuditCategory; actions: AuditAction[] }[] {
	const order: AuditCategory[] = [
		'people',
		'security',
		'spaces',
		'sharing',
		'integrations',
		'other'
	];

	return order
		.map((category) => ({
			category,
			actions: actions.filter((action) => categoryOf(action) === category)
		}))
		.filter((group) => group.actions.length > 0);
}

/** A short, readable summary of an event's details (scalars only). */
export function detailSummary(details: Readonly<Record<string, unknown>>): string {
	return Object.entries(details)
		.filter(([, value]) => ['string', 'number', 'boolean'].includes(typeof value))
		.filter(([key]) => !key.endsWith('_id'))
		.slice(0, 4)
		.map(([key, value]) => `${key.replaceAll('_', ' ')}: ${String(value)}`)
		.join(' · ');
}
