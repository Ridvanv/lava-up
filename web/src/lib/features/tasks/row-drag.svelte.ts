import { getContext, setContext } from 'svelte';
import { z } from 'zod';

export type DropTarget =
	| {
			readonly kind: 'row';
			readonly taskId: string;
			readonly place: 'before' | 'after';
			readonly zone: string;
	  }
	| { readonly kind: 'zone'; readonly zone: string } // end of a group / list
	| { readonly kind: 'sprint'; readonly sprintId: string };

const DRAG_CONTEXT = Symbol('rowDrag');

/** Drop targets are marked with data attributes and read back here (DOM values are untyped). */
const dropData = z.discriminatedUnion('drop', [
	z.object({ drop: z.literal('row'), taskId: z.string(), zone: z.string() }),
	z.object({ drop: z.literal('zone'), zone: z.string() }),
	z.object({ drop: z.literal('sprint'), sprintId: z.string() })
]);

/**
 * Pointer-event drag for task rows (plan 13.7: native pointer events, no DnD library). Press the
 * grip, move, release: works the same in every browser and in Electron, unlike HTML5 drag-and-drop.
 * Targets are elements with `data-drop="row|zone|sprint"` plus their ids.
 */
export class RowDrag {
	dragId = $state<string | null>(null);
	target = $state<DropTarget | null>(null);
	/** Reordering makes no sense while a column sort is active. */
	enabled = $state(true);

	readonly #onDrop: (taskId: string, target: DropTarget) => void;
	#stop: (() => void) | null = null;

	constructor(onDrop: (taskId: string, target: DropTarget) => void) {
		this.#onDrop = onDrop;
	}

	/** Called from the grip's pointerdown. */
	start(event: PointerEvent, taskId: string): void {
		if (!this.enabled || event.button !== 0) return;

		event.preventDefault();
		this.dragId = taskId;
		document.documentElement.classList.add('select-none', 'cursor-grabbing');

		const move = (moveEvent: PointerEvent) => {
			this.target = this.#targetAt(moveEvent.clientX, moveEvent.clientY);
		};
		const finish = () => {
			const target = this.target;

			this.end();
			if (target !== null) this.#onDrop(taskId, target);
		};
		const cancel = (keyEvent: KeyboardEvent) => {
			if (keyEvent.key === 'Escape') this.end();
		};

		window.addEventListener('pointermove', move);
		window.addEventListener('pointerup', finish, { once: true });
		window.addEventListener('keydown', cancel);
		this.#stop = () => {
			window.removeEventListener('pointermove', move);
			window.removeEventListener('pointerup', finish);
			window.removeEventListener('keydown', cancel);
		};
	}

	end(): void {
		this.#stop?.();
		this.#stop = null;
		this.dragId = null;
		this.target = null;
		document.documentElement.classList.remove('select-none', 'cursor-grabbing');
	}

	isTarget(target: DropTarget): boolean {
		return JSON.stringify(this.target) === JSON.stringify(target);
	}

	#targetAt(pointerX: number, pointerY: number): DropTarget | null {
		const host = document.elementFromPoint(pointerX, pointerY)?.closest('[data-drop]');

		if (!(host instanceof HTMLElement)) return null;
		const parsed = dropData.safeParse(host.dataset);

		if (!parsed.success) return null;
		const data = parsed.data;

		if (data.drop === 'zone') return { kind: 'zone', zone: data.zone };
		if (data.drop === 'sprint') return { kind: 'sprint', sprintId: data.sprintId };
		if (data.taskId === this.dragId) return null;
		const box = host.getBoundingClientRect();

		return {
			kind: 'row',
			taskId: data.taskId,
			zone: data.zone,
			place: pointerY < box.top + box.height / 2 ? 'before' : 'after'
		};
	}
}

export function setRowDrag(drag: RowDrag): void {
	setContext(DRAG_CONTEXT, drag);
}

export function getRowDrag(): RowDrag | null {
	return getContext<RowDrag | undefined>(DRAG_CONTEXT) ?? null;
}
