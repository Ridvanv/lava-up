import { getDesktopBridge } from './desktop/bridge';

/**
 * Copies text and resolves once it is on the clipboard; rejects when it cannot be copied.
 *
 * The desktop app has no clipboard permission for the page, so the shell writes the text
 * through the bridge. In a browser, `navigator.clipboard` is used, which needs a secure origin.
 */
export async function copyText(text: string): Promise<void> {
	const bridge = getDesktopBridge();

	if (bridge !== null) {
		await bridge.copyText(text);

		return;
	}

	await navigator.clipboard.writeText(text);
}
