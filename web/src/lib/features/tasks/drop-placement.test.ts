import { describe, expect, it } from 'vitest';
import { makeTask } from '#lib/testing/fixtures.js';
import { placement } from './drop-placement';

const tasks = ['a', 'b', 'c'].map((id) => makeTask({ id }));

describe('placement', () => {
	it('drops before and after a row, ignoring the dragged task itself', () => {
		expect(placement(tasks, 'c', { kind: 'row', taskId: 'a', place: 'before', zone: 's' })).toEqual(
			{ afterId: null, beforeId: 'a' }
		);
		expect(placement(tasks, 'a', { kind: 'row', taskId: 'b', place: 'after', zone: 's' })).toEqual({
			afterId: 'b',
			beforeId: 'c'
		});
		expect(
			placement(tasks, 'b', { kind: 'row', taskId: 'b', place: 'after', zone: 's' })
		).toBeNull();
	});

	it('appends at the end of a zone', () => {
		expect(placement(tasks, 'a', { kind: 'zone', zone: 's' })).toEqual({
			afterId: 'c',
			beforeId: null
		});
		expect(placement([], 'x', { kind: 'zone', zone: 's' })).toEqual({
			afterId: null,
			beforeId: null
		});
	});
});
