import path from 'node:path';
import { BrowserWindow, shell, type Session } from 'electron';
import { isAppUrl, isSafeExternalUrl } from './navigation.ts';

const OFFLINE_PAGE = path.join(__dirname, '..', '..', 'static', 'offline.html');
export const APP_ICON = path.join(__dirname, '..', '..', 'static', 'icon', 'icon.png');

/** A page of the app that asks for its own window (e.g. the chat pop-out: `/chat?window=chat`). */
export function isPopOutUrl(url: string, appOrigin: string): boolean {
	if (!isAppUrl(url, appOrigin)) return false;
	const parsed = new URL(url);

	return parsed.pathname === '/chat' && parsed.searchParams.get('window') === 'chat';
}

/** Locked-down window that loads only the app origin. */
export function createAppWindow(
	appUrl: URL,
	appSession: Session,
	startUrl: string = appUrl.href
): BrowserWindow {
	const popOut = startUrl !== appUrl.href;
	const window = new BrowserWindow({
		width: popOut ? 980 : 1440,
		height: popOut ? 760 : 900,
		minWidth: popOut ? 420 : 960,
		minHeight: popOut ? 480 : 640,
		title: 'Lava Up',
		icon: APP_ICON,
		backgroundColor: '#111116',
		show: false,
		webPreferences: {
			preload: path.join(__dirname, '..', 'preload', 'index.cjs'),
			session: appSession,
			contextIsolation: true,
			sandbox: true,
			nodeIntegration: false,
			nodeIntegrationInWorker: false,
			nodeIntegrationInSubFrames: false,
			webSecurity: true,
			allowRunningInsecureContent: false,
			webviewTag: false
		}
	});

	const { webContents } = window;
	const guard = (event: Electron.Event, url: string): void => {
		if (isAppUrl(url, appUrl.origin) || url.startsWith('file://')) return;
		event.preventDefault();
		if (isSafeExternalUrl(url)) void shell.openExternal(url);
	};
	webContents.on('will-navigate', guard);
	webContents.on('will-redirect', guard);
	webContents.setWindowOpenHandler(({ url }) => {
		// The app's own pop-out pages get another locked-down app window; anything else leaves the app.
		if (isPopOutUrl(url, appUrl.origin)) createAppWindow(appUrl, appSession, url);
		else if (isSafeExternalUrl(url)) void shell.openExternal(url);
		return { action: 'deny' };
	});

	// Network failure for the app itself → the bundled offline page (retry reloads the app).
	webContents.on('did-fail-load', (_event, errorCode, _description, url, isMainFrame) => {
		if (!isMainFrame || errorCode === -3 /* ERR_ABORTED */ || !isAppUrl(url, appUrl.origin)) return;
		void window.loadFile(OFFLINE_PAGE, { query: { retry: appUrl.href } });
	});

	window.once('ready-to-show', () => window.show());
	void window.loadURL(startUrl);
	return window;
}
