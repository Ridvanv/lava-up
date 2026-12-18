/** Field names a Google service account key file must have for FCM. */
const REQUIRED = ['client_email', 'private_key', 'token_uri'] as const;

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Why a pasted service account JSON cannot be saved, or null when it looks usable ('' means
 * "keep the stored one"). The server validates the key itself.
 */
export function accountProblem(raw: string): string | null {
	const text = raw.trim();

	if (text === '') return null;
	let parsed: unknown;

	try {
		parsed = JSON.parse(text);
	} catch {
		return 'This is not valid JSON. Paste the whole key file.';
	}
	if (!isRecord(parsed)) return 'Paste the whole key file (a JSON object).';
	if (parsed['type'] !== undefined && parsed['type'] !== 'service_account')
		return 'This is not a service account key (type must be service_account).';
	const missing = REQUIRED.filter((key) => {
		const value = parsed[key];

		return typeof value !== 'string' || value.trim() === '';
	});

	return missing.length === 0 ? null : `Missing ${missing.join(', ')}.`;
}
