/** A property value on the task page (ClickUp): plain until hovered, then a muted box; open menus keep it. */
export const FIELD_TRIGGER =
	'inline-flex h-8 max-w-full min-w-0 cursor-pointer items-center gap-1.5 rounded-md px-2 text-[13px] font-normal text-ink outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover disabled:pointer-events-none';

/** The "Empty" placeholder of an unset property. */
export const FIELD_EMPTY = 'text-ink3';

/** A tag or chip tinted with its own colour. */
export const tint = (color: string): string =>
	`color: ${color}; background: color-mix(in oklch, ${color} 18%, transparent)`;
