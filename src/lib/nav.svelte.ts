// Going from screen to screen: the screens left, to go back through, and the work not saved yet
// that leaving one would lose. The view itself is `app.view` (`state.svelte.ts`); only the
// functions here change it.

import { SvelteSet } from 'svelte/reactivity';
import { ask } from './dialogs.js';
import { leaving, samePlace, without } from './history.js';
import { messages } from './i18n/index.js';
import { app, type View } from './state.svelte.js';

/** What can lose work not saved, each losing more than the one before: turning to something else
 * in its screen (another page, another note), leaving the screen, closing the window. */
export type Leaving = 'turn' | 'screen' | 'window';
const REACH: Record<Leaving, number> = { turn: 0, screen: 1, window: 2 };

/** Work on screen that is not saved yet: a correction, a prompt, a workflow. */
export interface Draft {
	/** Whether it differs from what was opened. */
	dirty: () => boolean;
	/** Drops it, once the researcher has agreed to. */
	discard: () => void;
	/** The least that loses it, a turn inside its screen unless said: the names typed for a
	 * recording's speakers stay as its pieces are turned, and are asked about when the review is
	 * left. */
	lostBy?: Leaving;
}

/** Reactive, so that whether any holds changes is followed as drafts come and go. */
const drafts = new SvelteSet<Draft>();
let asking: Promise<boolean> | null = null;

/** Keeps a draft from being dropped unasked while it is on screen; the function returned lets
 * it go, for a component to call as it unmounts. */
export function guardDraft(draft: Draft): () => void {
	drafts.add(draft);
	return () => {
		drafts.delete(draft);
	};
}

/** Whether a draft on screen holds changes. Read in an effect, it follows them as they are
 * typed, for the shell to ask before the window closes or the app quits (`set_draft_open`). */
export function draftHeld(): boolean {
	return [...drafts].some((d) => d.dirty());
}

/** Does `then` at once when no draft it would lose holds changes; otherwise asks first, and
 * drops those drafts before doing it only if the researcher agrees. Leaving the screen and
 * turning to another piece in it both go through here, and so does closing the window or
 * quitting, so no way out loses a draft silently. */
export function leaveThen(then: () => void, by: Leaving = 'screen'): void {
	const dirty = [...drafts].filter((d) => REACH[d.lostBy ?? 'turn'] <= REACH[by] && d.dirty());
	if (dirty.length === 0) {
		then();
		return;
	}
	const m = messages();
	// A second way out tried while the question is up waits for the same answer.
	asking ??= ask(m.common.unsaved, { ok: m.common.discardChanges, cancel: m.common.keepEditing })
		.catch(() => false)
		.finally(() => (asking = null));
	void asking.then((discard) => {
		if (!discard) return;
		dirty.forEach((d) => d.discard());
		then();
	});
}

/** The screens left, to go back through; see `history.ts`. */
let past = $state<View[]>([]);
/** Where the work area was scrolled to on each screen left, beside `past`, so going back from a
 * review finds the list it was opened from where it was left (#388: Search's results, back from a
 * quotation's review). Any other screen gone back to starts at its top, as one opened does. */
let pastScroll: number[] = [];
/** How the window reads its work area's scroll; nothing until it says. */
let scrollOf: () => number = () => 0;
/** The scroll of the screen just gone back to, until the window takes it. */
let returnScroll: number | null = null;

/** Says how the window reads its work area's scroll, for a screen left to keep its place. */
export function readScrollWith(read: () => number): void {
	scrollOf = read;
}

/** The scroll the screen just gone back to had when it was left, once; null after `go`. */
export function takeReturnScroll(): number | null {
	const top = returnScroll;
	returnScroll = null;
	return top;
}

/** Opens a screen, the one left kept to come back to; with `replace`, in its place, as stepping
 * through a list of what to check does, so Back returns to the list. */
export function go(view: View, { replace = false } = {}): void {
	leaveThen(() => {
		if (!replace) {
			const next = leaving(past, $state.snapshot(app.view) as View, view);
			if (next !== past) pastScroll = [...pastScroll, scrollOf()].slice(-next.length);
			past = next;
		}
		returnScroll = null;
		app.view = view;
	});
}

/** Leaves out of what Back goes through the screens of something deleted (a job, a project, a
 * document), which would open empty. A screen of it still on view is replaced by `instead`. */
export function forget(gone: (view: View) => boolean, instead: View): void {
	if (gone(app.view)) {
		returnScroll = null;
		app.view = instead;
	}
	const left = without(past, app.view, gone);
	pastScroll = left.map(({ at }) => pastScroll[at] ?? 0);
	past = left.map(({ view }) => view);
}

/** Leaves out the screens of documents taken out of a project, or merged into another. */
export function forgetDocuments(projectId: string, ids: readonly string[]): void {
	forget((v) => v.name === 'projects' && !!v.documentId && ids.includes(v.documentId), {
		name: 'projects',
		projectId
	});
}

/** Which screen a view is, and of which project or job: the same as a project's pane, a
 * document opened in it or a review's page changes, another when the researcher goes to another
 * screen or another project's or job's. */
export function screenOf(view: View): string {
	const v = view as { name: string; projectId?: string; jobId?: string; sourceId?: string };
	return [v.name, v.projectId ?? '', v.jobId ?? '', v.sourceId ?? ''].join('\u0000');
}

/** Sets what the screen on view shows, as it changes inside it (a project's pane), so that
 * coming back to it shows the same; nothing is added to go back through. */
export function settle(view: View): void {
	app.view = view;
}

/** Whether there is a screen to go back to. */
export function canGoBack(): boolean {
	return past.length > 0;
}

/** The screen Back returns to, if any: for a Back button that names it. */
export function previousView(): View | undefined {
	return past[past.length - 1];
}

/** Goes back to the screen left last, as it was left. */
export function back(): void {
	if (past.length === 0) return;
	leaveThen(() => {
		const previous = past[past.length - 1];
		past = past.slice(0, -1);
		returnScroll = app.view.name === 'review' ? (pastScroll.at(-1) ?? null) : null;
		pastScroll = pastScroll.slice(0, -1);
		app.view = previous;
	});
}

/** Goes to `view` by going back, when that is where the screen was opened from, so it comes
 * back as it was left; otherwise opens it. For a link that names where it goes. */
export function returnTo(view: View): void {
	const previous = past[past.length - 1];
	if (previous && samePlace(previous, view)) back();
	else go(view);
}
