/**
 * Statuses marked "requires a work note" (e.g. Acceptance) ask the person moving a task there what
 * they did. Every status change asks through `askWorkNote`; the dialog in the app shell answers.
 * It lives at module level because task actions are created in many places; it only ever runs in
 * the browser.
 */
export type WorkNoteRequest = {
	readonly taskKey: string;
	readonly taskTitle: string;
	readonly statusName: string;
	readonly statusColor: string;
	readonly resolve: (note: string | null) => void;
};

class WorkNotePrompt {
	pending = $state<WorkNoteRequest | null>(null);

	ask(request: Omit<WorkNoteRequest, 'resolve'>): Promise<string | null> {
		this.pending?.resolve(null);

		return new Promise((resolve) => {
			this.pending = { ...request, resolve };
		});
	}

	answer(note: string | null): void {
		const pending = this.pending;

		this.pending = null;
		pending?.resolve(note === null || note.trim() === '' ? null : note.trim());
	}
}

export const workNotePrompt = new WorkNotePrompt();

/**
 * The note to send with a move into `status`: `undefined` when none is needed, `null` when the
 * person cancelled (the move must not happen).
 */
export async function noteFor(
	task: { readonly key: string; readonly title: string },
	status: { readonly name: string; readonly color: string; readonly requires_note?: boolean }
): Promise<string | null | undefined> {
	if (status.requires_note !== true) return undefined;

	return workNotePrompt.ask({
		taskKey: task.key,
		taskTitle: task.title,
		statusName: status.name,
		statusColor: status.color
	});
}
