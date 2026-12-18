/** Slack (px) for sub-pixel rounding, so a list that fits exactly is not collapsed. */
const EPSILON = 0.5;

/**
 * How many items, in order, fit in `available` px when each is `widths[i]` wide and they are `gap` apart.
 * If not all fit, room is kept for the "+N" badge (`overflowWidth`) after the last one shown, so the
 * caller never has to clip an item: it shows the first `count` and collapses the rest into the badge.
 */
export function fitCount(
	widths: readonly number[],
	available: number,
	gap: number,
	overflowWidth: number
): number {
	const total =
		widths.reduce((sum, width) => sum + width, 0) + gap * Math.max(widths.length - 1, 0);

	if (total <= available + EPSILON) return widths.length;

	let used = 0;
	let count = 0;

	for (const width of widths) {
		const next = used + (count > 0 ? gap : 0) + width;

		if (next + gap + overflowWidth > available + EPSILON) break;
		used = next;
		count += 1;
	}

	return count;
}
