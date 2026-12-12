// The one place in the interface that knows which operating system it runs on: the modifier
// key shortcuts use, how a shortcut is written, and what the system calls the places Kalamu
// uses. Components ask here rather than testing the OS themselves.

import { messages } from './i18n/index.js';

/** Whether the interface runs on a Mac, from the webview's user agent (WebKit on macOS). */
export const isMac =
	typeof navigator !== 'undefined' && /Macintosh|Mac OS X/.test(navigator.userAgent);

/** The system the interface runs on, from the webview's user agent: WebKitGTK names Linux.
 *  Shortcuts follow `isMac` alone, since Linux writes them as Windows does. */
export type System = 'windows' | 'macos' | 'linux';
export const system: System = isMac
	? 'macos'
	: typeof navigator !== 'undefined' && /Linux/.test(navigator.userAgent)
		? 'linux'
		: 'windows';

/** Where the webview serves the interface from: `http://tauri.localhost` on Windows, where
 *  WebView2 serves Tauri's pages over http, and `tauri://localhost` on macOS and Linux, whose
 *  WebKit serves them from a scheme of Tauri's own (`useHttpsScheme` is for Windows and Android
 *  only). Pages framed inside the app learn it: YouTube's player refuses a page with no http
 *  address (#377). Empty outside a webview (the unit tests). */
export const origin: string = typeof location !== 'undefined' ? location.origin : '';

/** The modifiers a key or a click is made with. */
type Held = Pick<KeyboardEvent, 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>;

/** Whether the shortcut modifier is held, and no other the shortcut does not name: Command on a
 *  Mac, Ctrl elsewhere, without the other of the two or Alt (Option). So ⌃⌘F, a Mac's Enter
 *  Full Screen, is not ⌘F, and AltGr on Windows, which reports Ctrl and Alt, is not Ctrl. Shift
 *  is refused unless the shortcut names it (`true`), or takes it or not (`'either'`), as Ctrl +
 *  does where + is Shift and =. */
export function primary(e: Held, mac = isMac, shift: boolean | 'either' = false): boolean {
	const [own, other] = mac ? [e.metaKey, e.ctrlKey] : [e.ctrlKey, e.metaKey];
	if (!own || other || e.altKey) return false;
	return shift === 'either' || Boolean(e.shiftKey) === shift;
}

/** Whether the wheel zooms rather than scrolls: with Ctrl on every system, as a trackpad pinch
 *  arrives, and with Command too on a Mac. */
export function zoomsWithWheel(e: WheelEvent, mac = isMac): boolean {
	return e.ctrlKey || (mac && e.metaKey);
}

/** The shortcut modifier alone, as each system writes it: "⌘" on a Mac, "Ctrl" elsewhere. */
export function modifier(mac = isMac): string {
	return mac ? '⌘' : messages().keys.ctrl;
}

/** A shortcut with that modifier, as each system writes it: "⌘N" on a Mac, "Ctrl N" elsewhere. */
export function shortcut(key: string, mac = isMac): string {
	return mac ? `⌘${key}` : `${messages().keys.ctrl} ${key}`;
}

/** A shortcut with Shift, as each system writes it: "⇧F" on a Mac, "Shift F" ("Maj F") elsewhere. */
export function shifted(key: string, mac = isMac): string {
	return mac ? `⇧${key}` : `${messages().keys.shift} ${key}`;
}

/** A shortcut with Alt, as each system writes it: "⌥←" on a Mac, "Alt ←" elsewhere. */
export function alted(key: string, mac = isMac): string {
	return mac ? `⌥${key}` : `${messages().keys.alt} ${key}`;
}

/** Whether a key goes back to the screen left: Alt and the left arrow, and ⌘[ on a Mac, as in
 *  the systems' own browsers. */
export function isBack(e: KeyboardEvent, mac = isMac): boolean {
	const only = (held: boolean) =>
		held && [e.ctrlKey, e.metaKey, e.altKey].filter(Boolean).length === 1;
	if (e.shiftKey) return false;
	if (mac && only(e.metaKey) && e.key === '[') return true;
	return only(e.altKey) && e.key === 'ArrowLeft';
}

/** How Back is written for this system. In a review Alt and the arrows turn the pages, so a
 *  Mac's ⌘[ is its only key there, and elsewhere there is none (`null`). */
export function backShortcut(inReview = false, mac = isMac): string | null {
	if (mac) return '⌘[';
	return inReview ? null : alted('←', mac);
}

/** Of words written for each system (`Show in File Explorer`, `Show in Finder`), this one's. */
export function forSystem<T>(choices: Record<System, T>, on: System = system): T {
	return choices[on];
}

/** What this system calls its keychain and the place the tray icon sits. */
export function osNames(on: System = system) {
	return messages().os[on];
}
