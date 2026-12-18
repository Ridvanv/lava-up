import type { Permission } from '@lavaup/sdk/rest';

export type SettingsSection = {
	readonly id: string;
	readonly label: string;
	readonly href: string;
	readonly group: 'Account' | 'Workspace' | 'Admin';
	/** Shown when the user has any of these (empty: everyone). */
	readonly anyOf: readonly Permission[];
};

/** The settings sidebar, in order (ClickUp-style: workspace settings, then admin tools). */
export const SETTINGS_SECTIONS: readonly SettingsSection[] = [
	{ id: 'account', label: 'My account', href: '/settings/account', group: 'Account', anyOf: [] },
	{ id: 'overview', label: 'Overview', href: '/settings/overview', group: 'Workspace', anyOf: [] },
	{ id: 'general', label: 'General', href: '/settings/general', group: 'Workspace', anyOf: [] },
	{
		id: 'members',
		label: 'Members',
		href: '/settings/members',
		group: 'Workspace',
		anyOf: ['users.view', 'users.manage']
	},
	{
		id: 'teams',
		label: 'Teams',
		href: '/settings/teams',
		group: 'Workspace',
		anyOf: ['groups.manage']
	},
	{
		id: 'spaces',
		label: 'Spaces',
		href: '/settings/spaces',
		group: 'Workspace',
		anyOf: ['workspaces.manage']
	},
	{
		id: 'templates',
		label: 'Templates',
		href: '/settings/templates',
		group: 'Workspace',
		anyOf: ['tasks.manage']
	},
	{
		id: 'integrations',
		label: 'Integrations',
		href: '/settings/integrations',
		group: 'Admin',
		anyOf: ['users.manage']
	},
	{
		id: 'audit',
		label: 'Audit log',
		href: '/settings/audit',
		group: 'Admin',
		anyOf: ['audit.view']
	}
];

export function visibleSections(
	can: (permission: Permission) => boolean
): readonly SettingsSection[] {
	return SETTINGS_SECTIONS.filter(
		(section) => section.anyOf.length === 0 || section.anyOf.some((permission) => can(permission))
	);
}

/** Whoever may open any settings page beyond General (the switcher shows "Workspace settings"). */
export function seesSettings(can: (permission: Permission) => boolean): boolean {
	return visibleSections(can).some((section) => section.anyOf.length > 0);
}

/** Preset workspace colours (the swatches in General). */
export const WORKSPACE_COLORS: readonly string[] = [
	'#7655f6',
	'#4f46e5',
	'#0ea5e9',
	'#14b8a6',
	'#22c55e',
	'#eab308',
	'#f97316',
	'#ef4444',
	'#ec4899',
	'#64748b'
];

export function isHexColor(value: string): boolean {
	return /^#[0-9a-f]{6}$/i.test(value.trim());
}
