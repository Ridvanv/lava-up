/** Small text helpers for profiles and presence. */

/** "Offline", "Last seen 5 min ago", "Last seen yesterday". */
export function lastSeen(iso: string | null, now = Date.now()): string {
	if (iso === null) return 'Offline';
	const minutes = Math.max(0, Math.round((now - Date.parse(iso)) / 60_000));

	if (minutes < 60) return `Last seen ${Math.max(minutes, 1)} min ago`;
	const hours = Math.round(minutes / 60);

	if (hours < 24) return `Last seen ${hours} h ago`;
	const days = Math.round(hours / 24);

	return days === 1 ? 'Last seen yesterday' : `Last seen ${days} days ago`;
}

/** "1:37 pm local time" for a time zone; `null` when the zone is unknown to this browser. */
export function localTime(timeZone: string | null, now = new Date()): string | null {
	if (timeZone === null) return null;
	try {
		return now.toLocaleTimeString(undefined, { timeZone, hour: 'numeric', minute: '2-digit' });
	} catch {
		return null;
	}
}

/** "7 mins", "3 h", "2 d" since a moment, for activity rows. */
export function ago(iso: string, now = Date.now()): string {
	const minutes = Math.max(0, Math.round((now - Date.parse(iso)) / 60_000));

	if (minutes < 1) return 'now';
	if (minutes < 60) return `${minutes} min${minutes === 1 ? '' : 's'}`;
	const hours = Math.round(minutes / 60);

	if (hours < 24) return `${hours} h`;

	return `${Math.round(hours / 24)} d`;
}

/** "Today", "Yesterday" or a date, for grouping activity by day. */
export function dayGroup(iso: string, now = new Date()): string {
	const day = new Date(iso).toDateString();

	if (day === now.toDateString()) return 'Today';
	if (day === new Date(now.getTime() - 86_400_000).toDateString()) return 'Yesterday';

	return new Date(iso).toLocaleDateString(undefined, {
		weekday: 'long',
		month: 'long',
		day: 'numeric'
	});
}

export type ClearAfter = 'never' | '30m' | '1h' | '4h' | 'today' | 'week';

export const CLEAR_AFTER_LABEL: Record<ClearAfter, string> = {
	never: "Don't clear",
	'30m': '30 minutes',
	'1h': '1 hour',
	'4h': '4 hours',
	today: 'Today',
	week: 'This week'
};

/** A select's value back as a choice; anything unknown means "Today". */
export function asClearAfter(value: string): ClearAfter {
	return value === 'never' ||
		value === '30m' ||
		value === '1h' ||
		value === '4h' ||
		value === 'today' ||
		value === 'week'
		? value
		: 'today';
}

/** When a status set now with this choice clears itself; `null` for never. */
export function clearAt(choice: ClearAfter, now = new Date()): Date | null {
	const at = new Date(now);

	switch (choice) {
		case 'never':
			return null;
		case '30m':
			return new Date(now.getTime() + 30 * 60_000);
		case '1h':
			return new Date(now.getTime() + 60 * 60_000);
		case '4h':
			return new Date(now.getTime() + 4 * 60 * 60_000);
		case 'today':
			at.setHours(23, 59, 0, 0);

			return at;
		case 'week': {
			// The coming Sunday evening (today, if it is Sunday).
			at.setDate(at.getDate() + ((7 - at.getDay()) % 7));
			at.setHours(23, 59, 0, 0);

			return at;
		}
	}
}

/** The coming Monday morning, for "OOO until Monday". */
export function nextMonday(now = new Date()): Date {
	const at = new Date(now);

	at.setDate(at.getDate() + ((8 - at.getDay()) % 7 || 7));
	at.setHours(8, 0, 0, 0);

	return at;
}

type StatusLike = {
	readonly status: {
		readonly emoji: string | null;
		readonly text: string | null;
		readonly expires_at: string | null;
	} | null;
};

/** "In a meeting · until 3:30 pm" (without the emoji) for tooltips; `null` with no status. */
export function statusLine(person: StatusLike | null, now = new Date()): string | null {
	const status = person?.status;

	if (status === null || status === undefined) return null;
	const text = status.text ?? '';

	if (status.expires_at === null) return text;
	const until = new Date(status.expires_at);
	const sameDay = until.toDateString() === now.toDateString();
	const label = sameDay
		? until.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' })
		: until.toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' });

	return text === '' ? `Until ${label}` : `${text} · until ${label}`;
}
