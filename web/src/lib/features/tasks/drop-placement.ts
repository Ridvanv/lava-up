import type { TaskResponse } from '@lavaup/sdk/rest';
import type { DropTarget } from './row-drag.svelte';

export type Placement = { readonly afterId: string | null; readonly beforeId: string | null };

/**
 * Where a dragged task lands among `ordered` (the target group's tasks in position order).
 * `afterId` feeds `PUT /tasks/{id}/position`; `beforeId` only helps place the row locally at once.
 */
export function placement(
	ordered: readonly TaskResponse[],
	draggedId: string,
	target: DropTarget
): Placement | null {
	const list = ordered.filter((task) => task.id !== draggedId);

	if (target.kind === 'zone') return { afterId: list.at(-1)?.id ?? null, beforeId: null };
	if (target.kind !== 'row' || target.taskId === draggedId) return null;
	const index = list.findIndex((task) => task.id === target.taskId);

	if (index === -1) return null;

	return target.place === 'before'
		? { afterId: list[index - 1]?.id ?? null, beforeId: list[index]?.id ?? null }
		: { afterId: list[index]?.id ?? null, beforeId: list[index + 1]?.id ?? null };
}
