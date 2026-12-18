import { expect, it } from 'vitest';
import { routeShape } from './route-shape';

it('picks the skeleton for the page being opened', () => {
	expect(routeShape('/(protected)/tasks/[taskId]')).toBe('task');
	expect(routeShape('/(protected)/spaces/[spaceId]/backlog')).toBe('list');
	expect(routeShape('/(protected)/sprints/[sprintId]/board')).toBe('list');
	expect(routeShape('/(protected)/spaces/[spaceId]/automations/new')).toBe('automations');
	expect(routeShape('/(protected)/spaces/[spaceId]/docs/[docId]')).toBe('doc');
	expect(routeShape('/(protected)/dashboard')).toBe('page');
	expect(routeShape(null)).toBe('page');
});
