import type { HTMLTextareaAttributes } from 'svelte/elements';
import type { WithElementRef, WithoutChildren } from '#lib/utils.js';

/** Textarea props in a .ts file so typed lint resolves them; `value` narrowed from Svelte's `any`. */
export type TextareaProps = WithoutChildren<
	WithElementRef<Omit<HTMLTextareaAttributes, 'value'> & { value?: string | null }>
>;
