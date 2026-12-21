// A document row's menu controller: opening from its ⋯ trigger, a right click on its row, or
// Shift+F10 / the menu key; light-dismissing cleanly on a second trigger press; anchoring at
// the pointer or under the opener; and placing focus after a row is removed.

import type { DocumentRow } from './bindings/DocumentRow.js';
import { isMenuKey, keepsOwnMenu } from './menu.js';

export type DocumentMenuOpener = 'title' | 'menu';

export interface OpenDocumentMenu {
	row: DocumentRow;
	x: number;
	y: number;
	opener: HTMLElement | null;
	openerKind: DocumentMenuOpener;
}

const MENU_OFFSET_Y = 4;

export class DocumentMenuController {
	/** The document whose row menu is open, where, and what opened it. */
	current = $state<OpenDocumentMenu | null>(null);
	/** Pressing a row's trigger while its own menu is already open lets light-dismiss close it
	 * without reopening it on the click that follows. */
	#dismissingId: string | null = null;

	isOpen(docId: string): boolean {
		return this.current?.row.document.id === docId;
	}

	/** Records a primary press on an open row trigger so the following click does not reopen it. */
	press(e: PointerEvent, docId: string): void {
		if (e.button !== 0 || !this.isOpen(docId)) return;
		this.#dismissingId = docId;
		const reset = () => {
			window.removeEventListener('pointerup', reset);
			window.removeEventListener('pointercancel', reset);
			setTimeout(() => {
				if (this.#dismissingId === docId) this.#dismissingId = null;
			});
		};
		window.addEventListener('pointerup', reset);
		window.addEventListener('pointercancel', reset);
	}

	/** Opens from a trigger click or a row's contextmenu event. */
	open(e: MouseEvent, row: DocumentRow): void {
		const context = e.type === 'contextmenu';
		if (context && keepsOwnMenu(e.target, getSelection()?.toString() ?? '')) return;
		if (!context && this.#dismissingId === row.document.id) {
			this.#dismissingId = null;
			return;
		}
		e.preventDefault();
		e.stopPropagation();
		// A synthetic keyboard contextmenu after Shift+F10 / ContextMenu on the same row
		// does not need to remount an already open menu.
		if (context && e.clientX === 0 && e.clientY === 0 && this.isOpen(row.document.id)) return;
		const target = e.currentTarget as HTMLElement;
		const tr = target.closest('tr') ?? target;
		const button =
			e.target instanceof Element ? e.target.closest<HTMLButtonElement>('button') : null;
		const opener = button ?? tr.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
		const pointer =
			context && (e.clientX !== 0 || e.clientY !== 0) ? { x: e.clientX, y: e.clientY } : null;
		this.#anchor(row, opener, tr, pointer);
	}

	/** Opens from Shift+F10 or the ContextMenu key on a row's title or trigger. */
	key(e: KeyboardEvent, row: DocumentRow): void {
		if (e.altKey || e.ctrlKey || e.metaKey || !isMenuKey(e)) return;
		e.preventDefault();
		e.stopPropagation();
		const opener = e.currentTarget as HTMLElement;
		this.#anchor(row, opener, opener, null);
	}

	/** Clears `at` when it is still the open menu. */
	close(at: OpenDocumentMenu): void {
		if (this.current === at) this.current = null;
	}

	#anchor(
		row: DocumentRow,
		opener: HTMLElement | null,
		fallback: HTMLElement,
		pointer: { x: number; y: number } | null
	): void {
		opener?.focus({ preventScroll: true });
		const at = (opener ?? fallback).getBoundingClientRect();
		const openerKind: DocumentMenuOpener = opener?.classList.contains('link') ? 'title' : 'menu';
		this.current = {
			row,
			x: pointer ? pointer.x : at.left,
			y: pointer ? pointer.y : at.bottom + MENU_OFFSET_Y,
			opener,
			openerKind
		};
	}
}

/** Moves focus after removing a row: to the equivalent title or trigger in the next or previous
 * row, then the search input if filtered to nothing, then the project's add actions. */
export function focusAfterDocumentRemoval({
	table,
	rowCount,
	removedIndex,
	openerKind,
	searchInput,
	main
}: {
	table: HTMLTableElement | null;
	rowCount: number;
	removedIndex: number;
	openerKind: DocumentMenuOpener;
	searchInput: HTMLInputElement | null;
	main: HTMLElement | null;
}): void {
	if (table?.isConnected && rowCount > 0) {
		const targetIndex = Math.min(Math.max(removedIndex, 0), rowCount - 1);
		const row = table.querySelector<HTMLTableRowElement>(`tr[data-row="${targetIndex}"]`);
		const primary = openerKind === 'title' ? 'button.link' : 'button[aria-haspopup="menu"]';
		const fallback = openerKind === 'title' ? 'button[aria-haspopup="menu"]' : 'button.link';
		const target =
			row?.querySelector<HTMLElement>(primary) ?? row?.querySelector<HTMLElement>(fallback);
		if (target) {
			target.focus({ preventScroll: true });
			return;
		}
	}
	if (searchInput?.isConnected) {
		searchInput.focus({ preventScroll: true });
		return;
	}
	const next =
		main?.querySelector<HTMLElement>('.add-actions button:not(:disabled)') ??
		main?.querySelector<HTMLElement>('button:not(:disabled)');
	next?.focus({ preventScroll: true });
}
