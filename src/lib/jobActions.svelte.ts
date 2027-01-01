// Renaming and deleting a job, the same from the sidebar, the Jobs page, a job's menu and its
// own page.

import { tick } from 'svelte';
import type { JobSummary } from './bindings/JobSummary.js';
import { giveFocusBack } from './keys.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { forget } from './nav.svelte.js';
import { forgetJobs } from './progress.svelte.js';
import { app, refreshJobs } from './state.svelte.js';
import { toast } from './toast.svelte.js';
import { ask } from './dialogs.js';
import { keepsOwnMenu } from './menu.js';
import { api } from './tauri.js';

/** A plain table cell has no focus of its own. Give Escape a control in the same row
 * to return to, even in WebKit where clicking a button need not focus it. */
export function jobMenuAt(e: MouseEvent, job: JobSummary) {
	const context = e.type === 'contextmenu';
	if (context && keepsOwnMenu(e.target, getSelection()?.toString() ?? '')) return null;
	e.preventDefault();
	e.stopPropagation();
	const row = e.currentTarget as HTMLElement;
	const button = e.target instanceof Element ? e.target.closest('button') : null;
	const opener = button ?? row.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
	opener?.focus({ preventScroll: true });
	const at = (opener ?? row).getBoundingClientRect();
	const pointer = context && (e.clientX !== 0 || e.clientY !== 0);
	return { job, x: pointer ? e.clientX : at.left, y: pointer ? e.clientY : at.bottom };
}

/**
 * Renames job `id` to the name typed, without spaces at its ends, unless that is empty or its
 * name already; the list of jobs is read again. Returns whether it was renamed; throws what the
 * core reports.
 */
export async function renameJob(id: string, typed: string): Promise<boolean> {
	const name = typed.trim();
	const job = app.jobs.find((j) => j.id === id);
	if (!name || !job || name === job.name) return false;
	await api.renameJob(id, name);
	await refreshJobs();
	return true;
}

/**
 * Asks, then deletes job `id`: a screen that shows it goes back to the jobs, and the list of
 * jobs is read again. Returns false when the researcher kept it; throws what the core reports.
 */
export async function deleteJob(id: string): Promise<boolean> {
	const job = app.jobs.find((j) => j.id === id);
	if (!job || !(await ask(messages().jobs.deleteConfirm(job.name)))) return false;
	await api.deleteJob(id);
	forgetJobs([id]);
	forget((view) => 'jobId' in view && view.jobId === id, { name: 'jobs' });
	await refreshJobs();
	return true;
}

/**
 * An item renamed in its row of a list (a job or a project): Enter or leaving the box renames it,
 * Escape gives up. What goes wrong is said in a toast, the list staying as it was. Finishing from
 * the keyboard returns focus to the control `restore` names for that item, unless focus has
 * already moved elsewhere.
 */
export class RowRename {
	/** The item being renamed, and the name typed so far. */
	editing = $state<{ id: string; name: string } | null>(null);
	readonly #restore: (id: string) => HTMLElement | null;
	readonly #save: (id: string, name: string) => Promise<boolean>;

	constructor(
		restore: (id: string) => HTMLElement | null,
		save: (id: string, name: string) => Promise<boolean> = renameJob
	) {
		this.#restore = restore;
		this.#save = save;
	}

	start(item: { id: string; name: string }): void {
		this.editing = { id: item.id, name: item.name };
	}

	commit = async (): Promise<void> => {
		const typed = this.editing;
		this.editing = null;
		if (!typed) return;
		try {
			await this.#save(typed.id, typed.name);
		} catch (e) {
			toast(describeError(e, messages()), { kind: 'error' });
		}
	};

	keys = async (e: KeyboardEvent): Promise<void> => {
		const typed = this.editing;
		if (!typed || e.isComposing || (e.key !== 'Enter' && e.key !== 'Escape')) return;
		e.preventDefault();
		e.stopPropagation();
		const input = e.currentTarget as HTMLInputElement;
		const saving = e.key === 'Enter' ? this.commit() : null;
		if (!saving) this.editing = null;
		// In the sidebar the actions button is drawn again as editing ends.
		await tick();
		const menu = this.#restore(typed.id);
		giveFocusBack(menu, input);
		if (!saving || !menu || document.activeElement !== menu) return;
		const top = menu.getBoundingClientRect().top;

		// Sorting can move a still-connected row and drop focus. A filter
		// may remove the row entirely, in which case use the list's fallback.
		// Never take focus back after the user has moved on while saving.
		const pending = new AbortController();
		const moved = () => pending.abort();
		for (const type of ['pointerdown', 'keydown', 'focusin']) {
			document.addEventListener(type, moved, { capture: true, signal: pending.signal });
		}
		try {
			await saving;
			await tick();
			if (pending.signal.aborted) return;
			const target = this.#restore(typed.id);
			if (document.activeElement === document.body) target?.focus({ preventScroll: true });
			if (target && document.activeElement === target) {
				// Keep a reordered row clear of the confirmation at the foot of the window.
				const movedRow = target === menu && target.getBoundingClientRect().top !== top;
				target.scrollIntoView({ block: movedRow ? 'center' : 'nearest', inline: 'nearest' });
			}
		} finally {
			pending.abort();
		}
	};
}

/** Puts the caret in a name box as it opens, the name selected. */
export function focusName(input: HTMLInputElement): void {
	input.focus();
	input.select();
}
