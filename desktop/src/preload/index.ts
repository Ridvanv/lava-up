import { contextBridge, ipcRenderer } from 'electron';

// window.lavaUp (plan 17.2). v1 exposes the contract version and copyText; notifications, badge and
// menu commands arrive with @lavaup/desktop-bridge. Nothing else is exposed to the page.
contextBridge.exposeInMainWorld(
	'lavaUp',
	Object.freeze({
		version: 1,
		copyText: (text: string): Promise<void> => ipcRenderer.invoke('lavaup:copy-text', text)
	})
);
