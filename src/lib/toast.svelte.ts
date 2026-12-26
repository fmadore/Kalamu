// The toast: a confirmation shown a few seconds, what it offers to undo, and a failure shown
// until dismissed. What is shown is kept in `app` (`state.svelte.ts`), where the window reads it.

import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { app } from './state.svelte.js';
import { openUrl } from './tauri.js';

/** A button in the toast: what it says, and what it does. Every one undoes what the toast
 * reports, so Ctrl+Z (⌘Z on a Mac) takes it too (`undoFromToast`). */
export interface ToastAction {
	label: string;
	run: () => void;
	/** What it puts back whole, as it stood before (a document's corrections, a region), by the
	 * names it goes by: withdrawn once that changes again, or it would erase the later change
	 * (`withdrawUndo`). */
	whole?: string[];
}

/** How long a toast shows: a confirmation four seconds, one that offers to undo twelve, long
 * enough for someone slow with a mouse to reach its button. */
export const TOAST_MS = 4000;
export const TOAST_ACTION_MS = 12000;

let toastTimer: ReturnType<typeof setTimeout> | undefined;
/** The last thing a toast offered to undo, until its twelve seconds are over: Ctrl+Z still
 * takes it when another message took the toast's place before the keyboard got there. */
let undoable: { action: ToastAction; until: number } | null = null;
/** What is on the toast, the pointer or the focus: while either is, it stays. */
const toastHeld = { pointer: false, focus: false };

function putToastAway() {
	// A toast that offered to undo, gone: so has the time to undo.
	if (app.toastAction) undoable = null;
	app.toast = null;
	app.toastAction = null;
}

/** Starts the toast's time again from its full length, unless it is held. */
function timeToast() {
	clearTimeout(toastTimer);
	if (toastHeld.pointer || toastHeld.focus || !app.toast) return;
	toastTimer = setTimeout(putToastAway, app.toastAction ? TOAST_ACTION_MS : TOAST_MS);
}

/** Shows a message for four seconds from the last time it was shown, even when it is the same
 * message again; with an action (`action`, such as undoing it), twelve, to leave time to take
 * it. It stays while the pointer or the focus is on it (`holdToast`). A failure
 * (`kind: 'error'`) is read out at once and stays until dismissed, so it can be read again. */
export function toast(
	message: string,
	options: { kind?: 'error'; action?: ToastAction } = {}
): void {
	if (options.kind === 'error') {
		app.toastError = { text: message, n: (app.toastError?.n ?? 0) + 1 };
		return;
	}
	app.toast = message;
	app.toastAction = options.action ?? null;
	if (options.action) undoable = { action: options.action, until: Date.now() + TOAST_ACTION_MS };
	timeToast();
}

/** Withdraws the Undo last offered when it would put back whole what is changing now (by any of
 * its names, `changing`): the change would be lost with it. The message stays its time, and an
 * Undo of anything else is kept. */
export function withdrawUndo(changing: string[]): void {
	const touches = (action: ToastAction | null | undefined) =>
		action?.whole?.some((name) => changing.includes(name)) ?? false;
	if (touches(undoable?.action)) undoable = null;
	if (!touches(app.toastAction)) return;
	app.toastAction = null;
	// Nothing else in the toast takes the focus, and a button gone does not say it left.
	toastHeld.focus = false;
	timeToast();
}

/** Keeps the toast while the pointer or the focus is on it (`held`); once both have left, its
 * time starts again. */
export function holdToast(by: 'pointer' | 'focus', held: boolean): void {
	toastHeld[by] = held;
	timeToast();
}

/** Takes the toast's action, and puts the toast away. */
export function takeToastAction(): void {
	const action = app.toastAction;
	undoable = null;
	clearTimeout(toastTimer);
	toastHeld.pointer = toastHeld.focus = false;
	putToastAway();
	action?.run();
}

/** Ctrl+Z (⌘Z) away from a field: undoes what the toast shown reports, when it offers to, or
 * what the last toast to offer it did within its twelve seconds, though another message took
 * its place. Says whether it did, so the key is taken only then. */
export function undoFromToast(): boolean {
	if (app.toast && app.toastAction) {
		takeToastAction();
		return true;
	}
	const last = undoable;
	undoable = null;
	if (!last || Date.now() > last.until) return false;
	last.action.run();
	return true;
}

/** Says, in the failure toast, why work nobody asked for just now failed (a list read again
 * in the background), in the interface language; not again while the same failure shows. */
export function sayFailure(e: unknown): void {
	const text = describeError(e, messages());
	if (app.toastError?.text !== text) toast(text, { kind: 'error' });
}

/** Says a failure of the launch after those already said and not dismissed: each is said once,
 * so none takes another's place. */
export function sayAtLaunch(message: string): void {
	const before = app.toastError?.text;
	toast(before ? `${before} ${message}` : message, { kind: 'error' });
}

/** Puts away the failure shown. */
export function dismissError(): void {
	app.toastError = null;
}

/** Open a web page in the default browser, and say so when it cannot be opened. */
export async function openLink(url: string): Promise<void> {
	try {
		await openUrl(url);
	} catch {
		toast(messages().common.linkFailed(url), { kind: 'error' });
	}
}
