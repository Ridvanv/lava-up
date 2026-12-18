import type { ProfileActivityResponse, StatusCategory } from '@lavaup/sdk/rest';
import {
	describeActivity,
	type ActivitySegment,
	type ActivityToken
} from '#lib/features/tasks/activity-text.js';

const isRecord = (value: unknown): value is Record<string, unknown> =>
	typeof value === 'object' && value !== null && !Array.isArray(value);

/** `{name, color}` the backend adds for statuses in a profile's activity. */
function named(value: unknown): ActivityToken | null {
	if (!isRecord(value) || typeof value['name'] !== 'string') return null;

	return {
		label: value['name'],
		color: typeof value['color'] === 'string' ? value['color'] : null
	};
}

/** One profile activity entry as a line ("changed status from ● To Do to ● Done"). */
export function profileActivityLine(
	event: ProfileActivityResponse,
	actor: { user_id: string; display_name: string }
): ActivitySegment[] {
	const details: Record<string, unknown> = isRecord(event.details) ? event.details : {};
	const statuses = new Map<string, ActivityToken>();
	const people = new Map<string, string>();
	const from = named(details['from_status']);
	const to = named(details['to_status']);

	if (from !== null && typeof details['from'] === 'string') statuses.set(details['from'], from);
	if (to !== null && typeof details['to'] === 'string') statuses.set(details['to'], to);
	if (typeof details['user_id'] === 'string' && typeof details['person_name'] === 'string') {
		people.set(details['user_id'], details['person_name']);
	}

	return describeActivity(
		{
			id: event.id,
			kind: event.kind,
			occurred_at: event.occurred_at,
			details,
			actor
		},
		{ statuses, people, tags: new Map() }
	);
}

const CATEGORIES: readonly StatusCategory[] = ['not_started', 'active', 'completed', 'cancelled'];

/** The backend sends the category as text; anything unknown counts as active. */
export function asCategory(value: string): StatusCategory {
	return CATEGORIES.find((category) => category === value) ?? 'active';
}
