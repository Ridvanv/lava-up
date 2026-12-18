/** The colours offered for statuses, field options, tags and workspaces (design tokens 13.2). */
export const PRESET_COLORS: readonly string[] = [
	'#7655f6',
	'#4f46e5',
	'#0ea5e9',
	'#14b8a6',
	'#22c55e',
	'#84cc16',
	'#eab308',
	'#f97316',
	'#ef4444',
	'#ec4899',
	'#a855f7',
	'#64748b'
];

export function isHexColor(value: string): boolean {
	return /^#[0-9a-f]{6}$/i.test(value.trim());
}

/** A stable preset colour for something that has no colour of its own (e.g. a space's tile). */
export function colorFor(seed: string): string {
	let hash = 0;

	for (const char of seed) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;

	return PRESET_COLORS[hash % PRESET_COLORS.length] ?? '#7655f6';
}
