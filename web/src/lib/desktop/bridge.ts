import { z } from 'zod';

// The desktop shell's bridge: Electron exposes `window.lavaUp`, browsers do not.
const bridgeSchema = z.object({
	version: z.literal(1),
	copyText: z.function({ input: [z.string()], output: z.promise(z.void()) })
});

export type DesktopBridge = z.infer<typeof bridgeSchema>;

/** The bridge inside the desktop app, otherwise null. What the page exposes is validated, never cast. */
export function getDesktopBridge(): DesktopBridge | null {
	if (!('lavaUp' in window)) return null;

	const parsed = bridgeSchema.safeParse(window.lavaUp);

	return parsed.success ? parsed.data : null;
}
