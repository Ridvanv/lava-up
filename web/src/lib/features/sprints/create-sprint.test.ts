import { describe, expect, it } from 'vitest';
import { defaultSprintDates, validateSprintDraft, type SprintDraft } from './create-sprint';

const draft = (overrides: Partial<SprintDraft> = {}): SprintDraft => ({
	name: 'Sprint 12',
	goal: '',
	startDate: '2026-12-04',
	endDate: '2026-12-17',
	leadId: 'user-1',
	...overrides
});

describe('defaultSprintDates', () => {
	it('starts today and runs two weeks, both days included', () => {
		expect(defaultSprintDates('2026-12-04')).toEqual({
			startDate: '2026-12-04',
			endDate: '2026-12-17'
		});
	});
});

describe('validateSprintDraft', () => {
	it('accepts a complete draft', () => {
		expect(validateSprintDraft(draft())).toEqual({});
	});

	it('requires a name, ignoring surrounding spaces', () => {
		expect(validateSprintDraft(draft({ name: '   ' })).name).toBeDefined();
	});

	it('rejects names over 100 characters', () => {
		expect(validateSprintDraft(draft({ name: 'a'.repeat(100) })).name).toBeUndefined();
		expect(validateSprintDraft(draft({ name: 'a'.repeat(101) })).name).toBeDefined();
	});

	it('rejects goals over 2,000 characters', () => {
		expect(validateSprintDraft(draft({ goal: 'g'.repeat(2_000) })).goal).toBeUndefined();
		expect(validateSprintDraft(draft({ goal: 'g'.repeat(2_001) })).goal).toBeDefined();
	});

	it('requires both dates and an end on or after the start', () => {
		expect(validateSprintDraft(draft({ startDate: '' })).startDate).toBeDefined();
		expect(validateSprintDraft(draft({ endDate: '' })).endDate).toBeDefined();
		expect(validateSprintDraft(draft({ endDate: '2026-12-03' })).endDate).toBeDefined();
		expect(validateSprintDraft(draft({ endDate: '2026-12-04' })).endDate).toBeUndefined();
	});

	it('requires a lead', () => {
		expect(validateSprintDraft(draft({ leadId: '' })).leadId).toBeDefined();
	});
});
