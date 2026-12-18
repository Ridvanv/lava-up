import { ApiError, NetworkError, TimeoutError } from '@lavaup/sdk';

/** One line for a toast: the backend's safe message, or a connection hint. */
export function describeApiError(error: unknown, fallback: string): string {
	if (error instanceof ApiError) {
		if (error.code === 'too_many_requests')
			return `Too many requests. Try again in ${String(error.retryAfterSeconds ?? 30)} s.`;

		return error.message;
	}
	if (error instanceof NetworkError || error instanceof TimeoutError)
		return "Can't reach Lava Up. Check your connection.";

	return fallback;
}
