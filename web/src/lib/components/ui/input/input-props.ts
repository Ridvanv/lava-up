import type { HTMLInputAttributes, HTMLInputTypeAttribute } from 'svelte/elements';
import type { WithElementRef } from '#lib/utils.js';

type InputType = Exclude<HTMLInputTypeAttribute, 'file'>;

/** Input props in a .ts file so typed lint resolves them; `value` narrowed from Svelte's `any`. */
export type InputProps = WithElementRef<
	Omit<HTMLInputAttributes, 'type' | 'value'> & { value?: string | number | null } & (
			{ type: 'file'; files?: FileList | null } | { type?: InputType; files?: undefined }
		)
>;
