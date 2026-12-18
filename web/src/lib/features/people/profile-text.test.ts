import { describe, expect, it } from 'vitest';
import { ago, clearAt, lastSeen, nextMonday } from './profile-text';

const now = new Date('2026-12-16T10:00:00'); // a Wednesday

describe('profile text', () => {
	it('says when someone was last seen', () => {
		expect(lastSeen(null)).toBe('Offline');
		expect(lastSeen(new Date(now.getTime() - 5 * 60_000).toISOString(), now.getTime())).toBe(
			'Last seen 5 min ago'
		);
		expect(lastSeen(new Date(now.getTime() - 26 * 3_600_000).toISOString(), now.getTime())).toBe(
			'Last seen yesterday'
		);
	});

	it('counts time since', () => {
		expect(ago(new Date(now.getTime() - 7 * 60_000).toISOString(), now.getTime())).toBe('7 mins');
	});

	it('works out when a status clears', () => {
		expect(clearAt('never', now)).toBeNull();
		expect(clearAt('1h', now)?.getHours()).toBe(11);
		expect(clearAt('week', now)?.getDay()).toBe(0);
		expect(nextMonday(now).getDay()).toBe(1);
		expect(nextMonday(new Date('2026-12-14T10:00:00')).getDate()).toBe(21);
	});
});
