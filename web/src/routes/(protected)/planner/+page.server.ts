import { todayIso } from '#lib/features/sprints/sprint-list.js';
import { rangeOf, SPANS, type Span } from '#lib/features/planner/workload.js';
import type { PageServerLoad } from './$types';

const isSpan = (value: string | null): value is Span => SPANS.some((span) => span.id === value);
const isDay = (value: string | null): value is string =>
	value !== null && /^\d{4}-\d{2}-\d{2}$/.test(value);

/** The planner: everyone's capacity, time off and scheduled work for the shown weeks. */
export const load: PageServerLoad = async ({ locals, url, depends }) => {
	depends('planner');
	const today = todayIso();
	const startParam = url.searchParams.get('start');
	const spanParam = url.searchParams.get('span');
	const span: Span = isSpan(spanParam) ? spanParam : 'two-weeks';
	const range = rangeOf(isDay(startParam) ? startParam : today, span);
	const planner = await locals.api.api.planner.overview({
		from: range.from,
		to: range.to,
		unscheduled: true
	});

	return { planner, range, span, today };
};
