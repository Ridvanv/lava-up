import type { SecretState } from '@lavaup/sdk/rest';

/** Random bytes as base64: the OneDrive backup key (32 bytes) and webhook secrets. */
export function randomBase64(bytes: number): string {
	const buffer = new Uint8Array(bytes);

	crypto.getRandomValues(buffer);

	return btoa(String.fromCharCode(...buffer));
}

/** A webhook secret GitHub accepts (hex, 40 characters). */
export function randomHex(bytes = 20): string {
	const buffer = new Uint8Array(bytes);

	crypto.getRandomValues(buffer);

	return Array.from(buffer, (byte) => byte.toString(16).padStart(2, '0')).join('');
}

export function isBackupKey(value: string): boolean {
	try {
		return atob(value.trim()).length === 32;
	} catch {
		return false;
	}
}

/** "acme/web" → owner and repository (GitHub's character rules). */
export function parseRepo(value: string): { owner: string; repo: string } | null {
	const match = /^([A-Za-z0-9_.-]{1,39})\/([A-Za-z0-9_.-]{1,100})$/.exec(
		value
			.trim()
			.replace(/^https?:\/\/github\.com\//, '')
			.replace(/\.git$/, '')
	);

	if (match === null) return null;
	const [, owner = '', repo = ''] = match;

	return repo === '.' || repo === '..' ? null : { owner, repo };
}

export function describeSecret(state: SecretState): string {
	if (!state.set) return 'Not set';
	if (state.source === 'environment') return 'Set on the server (environment)';

	return state.hint === null ? 'Saved' : `Saved · ends in ${state.hint}`;
}

export const BACKUP_INTERVALS: readonly { hours: number; label: string }[] = [
	{ hours: 0, label: 'Only when I click “Back up now”' },
	{ hours: 6, label: 'Every 6 hours' },
	{ hours: 12, label: 'Every 12 hours' },
	{ hours: 24, label: 'Daily' },
	{ hours: 168, label: 'Weekly' }
];

export function intervalLabel(hours: number): string {
	return (
		BACKUP_INTERVALS.find((interval) => interval.hours === hours)?.label ??
		`Every ${String(hours)} hours`
	);
}

export function formatBytes(bytes: number | null | undefined): string {
	if (bytes === null || bytes === undefined) return '—';
	if (bytes < 1024) return `${String(bytes)} B`;
	const units = ['KB', 'MB', 'GB'];
	let value = bytes / 1024;
	let unit = 0;

	while (value >= 1024 && unit < units.length - 1) {
		value /= 1024;
		unit += 1;
	}

	return `${value.toFixed(value < 10 ? 1 : 0)} ${units[unit] ?? 'GB'}`;
}

/** "3 Dec, 14:05" in the viewer's locale. */
export function shortDateTime(iso: string): string {
	return new Date(iso).toLocaleString('en-GB', {
		day: 'numeric',
		month: 'short',
		hour: '2-digit',
		minute: '2-digit'
	});
}
