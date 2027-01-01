// Renaming, archiving, restoring and deleting a project from its list, and the menu controller
// shared by the sidebar (`SidebarProjects`) and the Projects home page (`ProjectList`).

import type { ProjectSummary } from './bindings/ProjectSummary.js';
import { ask } from './dialogs.js';
import { messages } from './i18n/index.js';
import { forgetBrief } from './interviewBrief.svelte.js';
import { isMenuKey, keepsOwnMenu } from './menu.js';
import { forget, go } from './nav.svelte.js';
import { app, refreshProjects } from './state.svelte.js';
import { api } from './tauri.js';

export type ProjectMenuOpener = 'row' | 'menu';

export interface OpenProjectMenu {
	project: ProjectSummary;
	x: number;
	y: number;
	opener: HTMLElement | null;
	openerKind: ProjectMenuOpener;
}

const MENU_OFFSET_Y = 4;

/**
 * A project row's menu controller: opening from its `⋯` trigger, a right click on its row, or
 * Shift+F10 / the menu key; light-dismissing cleanly on a second trigger press; and anchoring at
 * the pointer or under the opener.
 */
export class ProjectMenuController {
	/** The project whose row menu is open, where, and what opened it. */
	current = $state<OpenProjectMenu | null>(null);
	/** Pressing a row's trigger while its own menu is already open lets light-dismiss close it
	 * without reopening it on the click that follows. */
	#dismissingId: string | null = null;

	isOpen(projectId: string): boolean {
		return this.current?.project.project.id === projectId;
	}

	/** Records a primary press on an open row trigger so the following click does not reopen it. */
	press(e: PointerEvent, projectId: string): void {
		if (e.button !== 0 || !this.isOpen(projectId)) return;
		this.#dismissingId = projectId;
		const reset = () => {
			window.removeEventListener('pointerup', reset);
			window.removeEventListener('pointercancel', reset);
			setTimeout(() => {
				if (this.#dismissingId === projectId) this.#dismissingId = null;
			});
		};
		window.addEventListener('pointerup', reset);
		window.addEventListener('pointercancel', reset);
	}

	/** Opens from a trigger click or a row's contextmenu event. */
	open(e: MouseEvent, project: ProjectSummary): void {
		const id = project.project.id;
		const context = e.type === 'contextmenu';
		if (context && keepsOwnMenu(e.target, getSelection()?.toString() ?? '')) return;
		if (!context && this.#dismissingId === id) {
			this.#dismissingId = null;
			return;
		}
		e.preventDefault();
		e.stopPropagation();
		// A synthetic keyboard contextmenu after Shift+F10 / ContextMenu on the same row
		// does not need to remount an already open menu.
		if (context && e.clientX === 0 && e.clientY === 0 && this.isOpen(id)) return;
		const target = e.currentTarget as HTMLElement;
		const row = target.closest('li') ?? target;
		const button =
			e.target instanceof Element ? e.target.closest<HTMLButtonElement>('button') : null;
		const opener = button ?? row.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
		const pointer =
			context && (e.clientX !== 0 || e.clientY !== 0) ? { x: e.clientX, y: e.clientY } : null;
		this.#anchor(project, opener, row, pointer);
	}

	/** Opens from Shift+F10 or the ContextMenu key on a row's button or trigger. */
	key(e: KeyboardEvent, project: ProjectSummary): void {
		if (e.altKey || e.ctrlKey || e.metaKey || !isMenuKey(e)) return;
		e.preventDefault();
		e.stopPropagation();
		const opener = e.currentTarget as HTMLElement;
		this.#anchor(project, opener, opener, null);
	}

	/** Clears `at` when it is still the open menu. */
	close(at: OpenProjectMenu): void {
		if (this.current === at) this.current = null;
	}

	#anchor(
		project: ProjectSummary,
		opener: HTMLElement | null,
		fallback: HTMLElement,
		pointer: { x: number; y: number } | null
	): void {
		opener?.focus({ preventScroll: true });
		const at = (opener ?? fallback).getBoundingClientRect();
		const openerKind: ProjectMenuOpener =
			opener?.getAttribute('aria-haspopup') === 'menu' ? 'menu' : 'row';
		this.current = {
			project,
			x: pointer ? pointer.x : at.left,
			y: pointer ? pointer.y : at.bottom + MENU_OFFSET_Y,
			opener,
			openerKind
		};
	}
}

/**
 * Renames project `id` to the name typed, without spaces at its ends, preserving its description,
 * unless the name is empty or unchanged; the list of projects is read again.
 */
export async function renameProject(id: string, typed: string): Promise<boolean> {
	const name = typed.trim();
	const found = app.projects.find((p) => p.project.id === id)?.project;
	if (!name || !found || name === found.name) return false;
	await api.updateProject(id, name, found.description);
	await refreshProjects();
	return true;
}

/**
 * Archives or restores project `id` and refreshes the list. Archiving the project currently open
 * leaves it cleanly for the Projects home page.
 */
export async function archiveProject(id: string, archived: boolean): Promise<boolean> {
	await api.archiveProject(id, archived);
	if (archived && app.view.name === 'projects' && app.view.projectId === id) {
		go({ name: 'projects' });
	}
	await refreshProjects();
	return true;
}

/**
 * Asks with the same confirmation as the project's workspace (including its copied originals
 * count), then deletes project `id`: any open view of it leaves for the Projects home page and
 * the list is read again. Returns false when the researcher kept it.
 */
export async function deleteProject(id: string): Promise<boolean> {
	const found = app.projects.find((p) => p.project.id === id)?.project;
	if (!found) return false;
	const copied = (await api.projectView(id).catch(() => null))?.copied_originals ?? 0;
	if (!(await ask(messages().projects.deleteConfirm(found.name, copied)))) return false;
	await api.deleteProject(id);
	forgetBrief(id);
	forget((view) => 'projectId' in view && view.projectId === id, { name: 'projects' });
	await refreshProjects();
	return true;
}

/** Moves focus after archiving or deleting a row from a project list: to the equivalent control
 * in the next or previous row, else to `fallback`, never taking focus if the user already moved
 * elsewhere. */
export function focusAfterProjectRemoval({
	list,
	rowCount,
	removedIndex,
	openerKind,
	fallback
}: {
	list: HTMLUListElement | null;
	rowCount: number;
	removedIndex: number;
	openerKind: ProjectMenuOpener;
	fallback: () => HTMLElement | null;
}): void {
	const now = document.activeElement;
	if (now && now !== document.body && now.isConnected) return;
	if (list?.isConnected && rowCount > 0) {
		const targetIndex = Math.min(Math.max(removedIndex, 0), rowCount - 1);
		const row = list.querySelector<HTMLLIElement>(`li[data-row="${targetIndex}"]`);
		const primary = openerKind === 'menu' ? 'button[aria-haspopup="menu"]' : 'button.project';
		const secondary = openerKind === 'menu' ? 'button.project' : 'button[aria-haspopup="menu"]';
		const target =
			row?.querySelector<HTMLElement>(primary) ?? row?.querySelector<HTMLElement>(secondary);
		if (target) {
			target.focus({ preventScroll: true });
			return;
		}
	}
	fallback()?.focus({ preventScroll: true });
}
