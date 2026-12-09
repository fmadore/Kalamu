// Where the keyboard goes in a menu opened from a job or a name (`ContextMenu`). Pure, so it is
// tested without the app.

/**
 * The item a key moves to among `count` items, from the one at `at` (-1 when none has the
 * focus): ↓ and ↑ go round, from the last to the first and back; Home and End go to the first
 * and last. -1 for any other key, which the menu leaves alone.
 */
export function menuTarget(count: number, at: number, key: string): number {
	if (key === 'ArrowDown') return (at + 1) % count;
	if (key === 'ArrowUp') return (at - 1 + count) % count;
	if (key === 'Home') return 0;
	if (key === 'End') return count - 1;
	return -1;
}

/** Whether a key opens the menu of what has the focus: the menu key, or Shift+F10. */
export function isMenuKey(e: KeyboardEvent): boolean {
	return e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10');
}

/**
 * Opens a menu from a right click, at the pointer, or from the keyboard (a `contextmenu` event
 * with no place), where `open` decides. WebKit on macOS opens the menu as the button goes down:
 * the menu then waits for it to come up, or that release would close it again at once.
 */
export function openFromClick(e: MouseEvent, open: (at: { x: number; y: number } | null) => void) {
	e.preventDefault();
	const at = e.clientX === 0 && e.clientY === 0 ? null : { x: e.clientX, y: e.clientY };
	if (e.buttons === 0) {
		open(at);
		return;
	}
	addEventListener('pointerup', () => setTimeout(() => open(at)), { once: true });
}

/**
 * Whether a right click may open the webview's own menu: on a field that is written in, or on a
 * selection, where it offers to cut, copy and paste. Elsewhere it offers a browser's actions
 * (back, reload, save as, print), which a desktop app has no use for, so it is withheld; a menu
 * of Kalamu's own has already prevented it.
 */
export function keepsOwnMenu(target: EventTarget | null, selected: string): boolean {
	if (selected.trim() !== '') return true;
	if (typeof Element === 'undefined' || !(target instanceof Element)) return false;
	return !!target.closest(
		'input, textarea, select, [contenteditable]:not([contenteditable="false"])'
	);
}

/** Copies `text`; a webview that refuses the clipboard to a script still copies a selection. */
export async function copyText(text: string): Promise<void> {
	try {
		await navigator.clipboard.writeText(text);
	} catch {
		document.execCommand('copy');
	}
}

/**
 * Copies a text that must first be asked for (from Rust). WebKit lets a script write to the
 * clipboard only while the click that asked is being handled, which an answer awaited first
 * outlasts: the clipboard is promised the text during the click and given it when it comes,
 * in WebKit as in WebView2. Where that is not offered, the text is written once it comes.
 * Rejects, writing nothing, when the text cannot be had or the clipboard refuses it.
 */
export async function copyLater(text: Promise<string>): Promise<void> {
	const clipboard = navigator.clipboard;
	if (typeof ClipboardItem !== 'undefined' && typeof clipboard?.write === 'function') {
		const blob = text.then((t) => new Blob([t], { type: 'text/plain' }));
		await clipboard.write([new ClipboardItem({ 'text/plain': blob })]);
		return;
	}
	await clipboard.writeText(await text);
}
