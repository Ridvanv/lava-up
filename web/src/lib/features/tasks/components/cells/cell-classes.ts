/** Shared look of an editable cell trigger: fills its cell, inset so neighbouring hover outlines never touch, and hovering outlines the whole cell (the value sits inside). */
export const CELL_TRIGGER =
	'mx-1 flex h-8 w-[calc(100%-0.5rem)] min-w-0 cursor-pointer items-center justify-start gap-1.5 rounded-md border border-transparent px-1.5 text-[13px] font-normal text-ink outline-none hover:border-line focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:border-line data-[state=open]:bg-hover disabled:pointer-events-none';
