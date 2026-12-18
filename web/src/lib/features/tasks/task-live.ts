import { refreshAll } from '$app/navigation';
import type { AppProviderClass } from '#lib/providers/app/app-provider.js';

const DEBOUNCE_MS = 250;
/** Automations run in a background job a moment after the change that triggered them. */
const FOLLOW_DELAYS_MS = [400, 400, 600, 800, 1200, 2000, 3000];

/**
 * Keeps an open task page current: any live "task changed" hint for this task (a comment an
 * automation posted, someone else's edit) reloads the page data, debounced. Returns the cleanup.
 */
export function watchTask(app: AppProviderClass, taskId: string): () => void {
	const events = app.client.live.events;
	let timer: ReturnType<typeof setTimeout> | undefined;

	events.start();
	const off = events.on('taskChanged', (event) => {
		if (event.payload.taskId !== taskId) return;
		clearTimeout(timer);
		timer = setTimeout(() => void refreshAll(), DEBOUNCE_MS);
	});

	return () => {
		clearTimeout(timer);
		off();
	};
}

let following = 0;

/**
 * After an edit on the task: checks a few times whether an automation has just run on it and, as
 * soon as one has, reloads so its comment or changes show without a manual refresh. A newer edit
 * replaces the previous follow-up.
 */
export async function followAutomations(app: AppProviderClass, taskId: string): Promise<void> {
	const run = ++following;
	const since = Date.now() - 1000;

	for (const delay of FOLLOW_DELAYS_MS) {
		await new Promise((done) => setTimeout(done, delay));
		if (run !== following) return;
		try {
			const page = await app.api.automations.ofTask(taskId, { limit: 5 });

			if (page.items.some((item) => Date.parse(item.finished_at) >= since)) {
				await refreshAll();

				return;
			}
		} catch {
			return; // the page still works; the next load shows it
		}
	}
}
