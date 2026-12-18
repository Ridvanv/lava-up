import { cn } from '#lib/utils.js';

/** A pickable chip: bordered and muted, tinted violet when picked (13.4 "selected"). */
export function chipClass(picked: boolean): string {
	return cn(
		'h-7 gap-1.5 rounded-md border border-line px-2.5 text-[12.5px] font-normal text-ink2',
		picked && 'border-lava/50 bg-lava/15 text-lava2 hover:bg-lava/20 hover:text-lava2'
	);
}
