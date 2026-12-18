/**
 * OverflowList — a one-line list of chips that measures the room it gets and shows only the chips
 * that fit in full; the rest collapse into a "+N" badge (the full list lives on the task page). Recomputes on resize.
 * <OverflowList items={task.tags} key={(tag) => tag.id} name={(tag) => tag.name} label="tags">{#snippet item(tag)}…{/snippet}</OverflowList>
 */
export { default as OverflowList } from './overflow-list.svelte';

export { fitCount } from './fit';
