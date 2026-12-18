/** 200 → "3h 20m", 45 → "45m", 120 → "2h" (ClickUp's estimate and tracked-time labels). */
export function formatMinutes(total: number): string {
	const hours = Math.floor(total / 60);
	const minutes = Math.round(total % 60);

	if (hours === 0) return `${String(minutes)}m`;

	return minutes === 0 ? `${String(hours)}h` : `${String(hours)}h ${String(minutes)}m`;
}

/** A running timer's clock: 75 → "1:15", 3725 → "1:02:05". */
export function formatClock(seconds: number): string {
	const pad = (value: number) => String(value).padStart(2, '0');
	const hours = Math.floor(seconds / 3600);
	const minutes = Math.floor((seconds % 3600) / 60);
	const rest = Math.floor(seconds % 60);

	return hours > 0
		? `${String(hours)}:${pad(minutes)}:${pad(rest)}`
		: `${String(minutes)}:${pad(rest)}`;
}

const PART = /(\d+(?:[.,]\d+)?)\s*([hm]?)/gy;

/**
 * Reads an estimate as typed in ClickUp: "3h 20m", "1.5h", "90m", or a bare number of hours ("2").
 * Returns whole minutes, or null when the text is not an estimate.
 */
export function parseEstimate(text: string): number | null {
	const input = text.trim().toLowerCase().replaceAll(/\s+/g, ' ');

	if (input === '') return null;
	PART.lastIndex = 0;
	let total = 0;
	let index = 0;

	while (index < input.length) {
		if (input[index] === ' ') {
			index += 1;
			continue;
		}
		PART.lastIndex = index;
		const match = PART.exec(input);

		if (match === null) return null;
		const value = Number((match[1] ?? '').replace(',', '.'));

		total += match[2] === 'm' ? value : value * 60;
		index = PART.lastIndex;
	}

	const minutes = Math.round(total);

	return minutes > 0 && minutes <= 525_600 ? minutes : null;
}
