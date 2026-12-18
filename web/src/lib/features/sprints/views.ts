import type { LucideIcon } from '@lucide/svelte';
import ListIcon from '@lucide/svelte/icons/list';

export type SprintViewId = 'list';

export type SprintViewDef = {
	readonly id: SprintViewId;
	readonly label: string;
	readonly description: string;
	/** Sub-path under /sprints/[sprintId]; '' is the List view. */
	readonly path: '';
	readonly icon: LucideIcon;
	readonly tone: string;
};

/** The sprint views shown in the tab bar. Only the List view is kept for now. */
export const SPRINT_VIEWS: readonly SprintViewDef[] = [
	{
		id: 'list',
		label: 'List',
		description: 'Tasks grouped by status',
		path: '',
		icon: ListIcon,
		tone: 'text-lava2'
	}
];

export function viewFromRouteId(routeId: string | null): SprintViewId | null {
	if (routeId === null || !routeId.startsWith('/(protected)/sprints/[sprintId]')) return null;
	const rest = routeId.slice('/(protected)/sprints/[sprintId]'.length);

	return SPRINT_VIEWS.find((view) => view.path === rest)?.id ?? null;
}

export function viewHref(sprintPath: string, view: SprintViewDef): string {
	return `${sprintPath}${view.path}`;
}
