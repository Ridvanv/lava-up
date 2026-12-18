/** Mirrors the backend (groups/values.rs): names up to 100 characters; keys 2 to 10 letters and digits, starting with a letter. */
export const MAX_LIST_NAME = 100;

const MIN_KEY = 2;
const MAX_KEY = 10;
/** Keys built from a name are at most this long, so a numbered suffix still fits in `MAX_KEY`. */
const MAX_BASE_KEY = 4;
const FALLBACK_KEY = 'LIST';

export function listNameError(name: string): string | null {
	if (name.trim() === '') return 'Give the list a name.';
	if (name.trim().length > MAX_LIST_NAME)
		return `Keep the name under ${String(MAX_LIST_NAME + 1)} characters.`;

	return null;
}

/**
 * The key of a new list, from its name: initials for several words ("Web app" → "WA"), the first letters
 * of one word ("Engineering" → "ENGI"). Keys are permanent and unique in the workspace, so a key already
 * in use gets a number ("WA2"). The name is only a starting point.
 */
export function suggestListKey(name: string, takenKeys: readonly string[]): string {
	const words = name
		.toUpperCase()
		.split(/[^A-Z0-9]+/)
		.filter((word) => word !== '');
	const joined = words.length > 1 ? words.map((word) => word.charAt(0)).join('') : (words[0] ?? '');
	const base = joined.replace(/^[0-9]+/, '').slice(0, MAX_BASE_KEY);
	const seed = base.length >= MIN_KEY ? base : FALLBACK_KEY;
	const taken = new Set(takenKeys.map((key) => key.toUpperCase()));

	let candidate = seed;
	let suffix = 2;

	while (taken.has(candidate)) {
		candidate = `${seed.slice(0, MAX_KEY - String(suffix).length)}${String(suffix)}`;
		suffix += 1;
	}

	return candidate;
}
