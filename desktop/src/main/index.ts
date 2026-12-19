import { app, BrowserWindow, clipboard, ipcMain, session } from 'electron';
import { isCopyableText } from './clipboard.ts';
import { isAppUrl, resolveAppUrl } from './navigation.ts';
import { APP_ICON, createAppWindow } from './window.ts';

app.setName('Lava Up');

// Plan 17.4: the URL is baked in at package time; LAVAUP_APP_URL overrides it in development.
const appUrl = resolveAppUrl(process.env['LAVAUP_APP_URL'], app.isPackaged);

if (!app.requestSingleInstanceLock()) {
	app.quit();
} else {
	let mainWindow: BrowserWindow | null = null;

	app.on('second-instance', () => {
		if (mainWindow === null) return;
		if (mainWindow.isMinimized()) mainWindow.restore();
		mainWindow.focus();
	});

	app.on('web-contents-created', (_event, contents) => {
		contents.on('will-attach-webview', (event) => event.preventDefault());
	});

	void app.whenReady().then(() => {
		// Unpackaged runs show Electron's own dock icon on macOS; a packaged build takes static/icon/icon.icns.
		if (process.platform === 'darwin' && !app.isPackaged) app.dock?.setIcon(APP_ICON);

		// Cookies live in Chromium's encrypted store; the main process never reads them.
		const appSession = session.fromPartition('persist:lavaup');
		appSession.setPermissionRequestHandler((contents, permission, callback) => {
			const sameOrigin = new URL(contents.getURL()).origin === appUrl.origin;
			callback(permission === 'notifications' && sameOrigin);
		});
		appSession.setPermissionCheckHandler(() => false);

		// The page has no clipboard permission, so the shell writes the text for it (plan 17.2). Only the app's
		// own pages may ask, and only for plain text.
		ipcMain.handle('lavaup:copy-text', (event, text: unknown) => {
			if (!isAppUrl(event.senderFrame?.url ?? '', appUrl.origin) || !isCopyableText(text))
				throw new Error('Copying this text is not allowed.');
			clipboard.writeText(text);
		});

		mainWindow = createAppWindow(appUrl, appSession);
		mainWindow.on('closed', () => (mainWindow = null));

		app.on('activate', () => {
			if (BrowserWindow.getAllWindows().length === 0) mainWindow = createAppWindow(appUrl, appSession);
		});
	});

	app.on('window-all-closed', () => {
		if (process.platform !== 'darwin') app.quit();
	});
}
