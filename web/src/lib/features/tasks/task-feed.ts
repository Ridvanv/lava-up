import type { ActivityResponse, CommentResponse } from '@lavaup/sdk/rest';
import { todayIso } from '#lib/features/sprints/sprint-list.js';
import { isCommentEvent } from './activity-text';

export type FeedFilter = 'all' | 'comments' | 'activity';

export type FeedEntry =
	| {
			readonly id: string;
			readonly at: string;
			readonly kind: 'comment';
			readonly comment: CommentResponse;
	  }
	| {
			readonly id: string;
			readonly at: string;
			readonly kind: 'activity';
			readonly event: ActivityResponse;
	  };

export interface FeedDay {
	readonly day: string;
	readonly label: string;
	readonly entries: readonly FeedEntry[];
}

const LONG_DAY = new Intl.DateTimeFormat('en-US', {
	weekday: 'long',
	month: 'long',
	day: 'numeric'
});

/** "Today", "Yesterday" or "Wednesday, December 2" for a local `YYYY-MM-DD`. */
export function dayLabel(day: string, now = new Date()): string {
	const today = todayIso(now);
	const yesterday = todayIso(new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1));

	if (day === today) return 'Today';
	if (day === yesterday) return 'Yesterday';
	const [year, month, date] = day.split('-').map(Number);

	return LONG_DAY.format(new Date(year ?? 0, (month ?? 1) - 1, date ?? 1));
}

/**
 * Comments and history in one timeline, oldest first and grouped by local day (ClickUp's task feed).
 * "all" leaves out the comment events (the comments are shown), "activity" keeps them.
 */
export function buildFeed(
	comments: readonly CommentResponse[],
	activity: readonly ActivityResponse[],
	filter: FeedFilter,
	now = new Date()
): FeedDay[] {
	const entries: FeedEntry[] = [
		...(filter === 'activity'
			? []
			: comments.map((comment): FeedEntry => ({
					id: comment.id,
					at: comment.created_at,
					kind: 'comment',
					comment
				}))),
		...(filter === 'comments'
			? []
			: activity
					.filter((event) => filter === 'activity' || !isCommentEvent(event.kind))
					.map((event): FeedEntry => ({
						id: event.id,
						at: event.occurred_at,
						kind: 'activity',
						event
					})))
	].sort((left, right) => left.at.localeCompare(right.at));
	const days = Map.groupBy(entries, (entry) => todayIso(new Date(entry.at)));

	return [...days].map(([day, items]) => ({ day, label: dayLabel(day, now), entries: items }));
}
