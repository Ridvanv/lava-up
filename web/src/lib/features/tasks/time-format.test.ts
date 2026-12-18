import { describe, expect, it } from 'vitest';
import { formatClock, formatMinutes, parseEstimate } from './time-format';

describe('formatMinutes', () => {
	it('shows hours and minutes', () => {
		expect(formatMinutes(200)).toBe('3h 20m');
		expect(formatMinutes(45)).toBe('45m');
		expect(formatMinutes(120)).toBe('2h');
	});
});

describe('formatClock', () => {
	it('shows minutes and seconds, then hours', () => {
		expect(formatClock(75)).toBe('1:15');
		expect(formatClock(3725)).toBe('1:02:05');
	});
});

describe('parseEstimate', () => {
	it('reads hours and minutes', () => {
		expect(parseEstimate('3h 20m')).toBe(200);
		expect(parseEstimate('3h20m')).toBe(200);
		expect(parseEstimate('1.5h')).toBe(90);
		expect(parseEstimate('90m')).toBe(90);
		expect(parseEstimate('2')).toBe(120);
	});

	it('rejects text that is not an estimate', () => {
		expect(parseEstimate('')).toBeNull();
		expect(parseEstimate('soon')).toBeNull();
		expect(parseEstimate('0m')).toBeNull();
	});
});
