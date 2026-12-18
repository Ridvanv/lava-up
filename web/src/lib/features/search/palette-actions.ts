import type { LucideIcon } from '@lucide/svelte';
import CalendarDaysIcon from '@lucide/svelte/icons/calendar-days';
import HouseIcon from '@lucide/svelte/icons/house';
import InboxIcon from '@lucide/svelte/icons/inbox';
import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
import PlusIcon from '@lucide/svelte/icons/plus';
import SettingsIcon from '@lucide/svelte/icons/settings';
import { SPRINT_VIEWS, type SprintViewId } from '#lib/features/sprints/views.js';

export type PaletteActionId =
	| 'create-task'
	| 'my-work'
	| 'inbox'
	| 'planner'
	| 'chat'
	| 'dashboards'
	| 'workspace-settings'
	| 'create-space'
	| `view-${SprintViewId}`;

export type PaletteAction = {
	readonly id: PaletteActionId;
	readonly label: string;
	readonly icon: LucideIcon;
	/** `sprint-page` actions need an open sprint. */
	readonly available: 'always' | 'sprint-page';
};

/** The palette's ACTIONS group, in display order. */
export const PALETTE_ACTIONS: readonly PaletteAction[] = [
	{ id: 'create-task', label: 'Create task', icon: PlusIcon, available: 'sprint-page' },
	{ id: 'my-work', label: 'Go to My Work', icon: HouseIcon, available: 'always' },
	{ id: 'inbox', label: 'Go to Inbox', icon: InboxIcon, available: 'always' },
	{ id: 'planner', label: 'Open Planner', icon: CalendarDaysIcon, available: 'always' },
	{ id: 'chat', label: 'Open Chat', icon: MessagesSquareIcon, available: 'always' },
	{ id: 'dashboards', label: 'Open Dashboards', icon: LayoutDashboardIcon, available: 'always' },
	{
		id: 'workspace-settings',
		label: 'Workspace settings',
		icon: SettingsIcon,
		available: 'always'
	},
	{ id: 'create-space', label: 'Create space', icon: PlusIcon, available: 'always' },
	...SPRINT_VIEWS.map((view): PaletteAction => ({
		id: `view-${view.id}`,
		label: `Switch to ${view.label} view`,
		icon: view.icon,
		available: 'sprint-page'
	}))
];

export function matchesQuery(label: string, query: string): boolean {
	const words = query
		.trim()
		.toLowerCase()
		.split(/\s+/)
		.filter((word) => word !== '');
	const text = label.toLowerCase();

	return words.every((word) => text.includes(word));
}
