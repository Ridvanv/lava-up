/** 532 → "532 B", 2048 → "2 KB", 3_500_000 → "3.3 MB". */
export function formatBytes(bytes: number): string {
	if (bytes < 1024) return `${String(bytes)} B`;
	const units = ['KB', 'MB', 'GB'] as const;
	let value = bytes / 1024;
	let unit = 0;

	while (value >= 1024 && unit < units.length - 1) {
		value /= 1024;
		unit += 1;
	}

	return `${value >= 10 || Number.isInteger(value) ? String(Math.round(value)) : value.toFixed(1)} ${units[unit] ?? 'GB'}`;
}

/** "report.final.pdf" → "PDF"; no extension → "FILE". */
export function fileExtension(name: string): string {
	const dot = name.lastIndexOf('.');

	return dot <= 0 || dot === name.length - 1
		? 'FILE'
		: name
				.slice(dot + 1)
				.toUpperCase()
				.slice(0, 4);
}
