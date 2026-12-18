import { describe, expect, it } from 'vitest';
import { bySpace, toggleAccess } from './team-access';

describe('bySpace', () => {
	it('groups lists by space in order', () => {
		const list = (id: string, spaceId: string) => ({
			id,
			name: id,
			key: id.toUpperCase(),
			spaceId,
			spaceName: spaceId
		});

		expect(bySpace([list('a', 's1'), list('b', 's2'), list('c', 's1')])).toEqual([
			{ spaceId: 's1', spaceName: 's1', lists: [list('a', 's1'), list('c', 's1')] },
			{ spaceId: 's2', spaceName: 's2', lists: [list('b', 's2')] }
		]);
	});
});

describe('toggleAccess', () => {
	it('adds and removes a team without touching the input', () => {
		const access = { l1: ['t1'] };

		expect(toggleAccess(access, 'l1', 't2', true)).toEqual({ l1: ['t1', 't2'] });
		expect(toggleAccess(access, 'l1', 't1', false)).toEqual({ l1: [] });
		expect(toggleAccess(access, 'l2', 't1', true)).toEqual({ l1: ['t1'], l2: ['t1'] });
		expect(access).toEqual({ l1: ['t1'] });
	});
});
