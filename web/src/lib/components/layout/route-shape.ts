/** The layout a page has, so a skeleton of that shape shows while it loads. */
export type RouteShape = 'list' | 'task' | 'automations' | 'doc' | 'page';

export function routeShape(routeId: string | null): RouteShape {
	if (routeId === null) return 'page';
	if (routeId.includes('/tasks/[taskId]')) return 'task';
	if (routeId.includes('/docs')) return 'doc';
	if (routeId.includes('/automations')) return 'automations';
	if (routeId.includes('/backlog') || routeId.includes('/sprints/[sprintId]')) return 'list';

	return 'page';
}
