// Pure helpers for reviewing a quick decision on one document: ordering set-ups, turning
// answers into per-option/per-level probability breakdowns, locating a referenced piece, and
// picking the document's project decision from `DecisionView`.

import type { DecisionView } from './bindings/DecisionView.js';
import type { FileDecision } from './bindings/FileDecision.js';
import type { InputKind } from './bindings/InputKind.js';
import type { PieceRead } from './bindings/PieceRead.js';
import type { PieceRef } from './bindings/PieceRef.js';
import type { Question } from './bindings/Question.js';
import type { Said } from './bindings/Said.js';
import type { SetupDecisions } from './bindings/SetupDecisions.js';
import type { StripItem } from './components/PageStrip.svelte';
import type { Messages } from './i18n/index.js';
import { pieceName, pieceNumber } from './pieces.js';

export interface BreakdownItem {
	label: string;
	probability: number;
	chosen: boolean;
}

/** Set-ups in review order: `lead` first when present, the rest in the table's order. */
export function orderedSetups(
	setups: SetupDecisions[],
	lead: string | undefined
): SetupDecisions[] {
	const first = setups.find((s) => s.setup_id === lead);
	return first ? [first, ...setups.filter((s) => s !== first)] : setups;
}

/** How `ReviewFrame` displays a source of this kind. */
export function sourceKindOf(kind: InputKind | undefined): 'scan' | 'text' | 'player' {
	if (kind === 'text' || kind === 'captions' || kind === 'ocr_xml') return 'text';
	if (kind === 'audio' || kind === 'video' || kind === 'youtube') return 'player';
	return 'scan';
}

/** One row per option or level with its probability and whether it is the chosen answer. */
export function breakdown(
	said: Said,
	question: Question | undefined,
	t: Messages['decisions']
): BreakdownItem[] {
	switch (said.type) {
		case 'yes_no':
			return [
				{ label: t.yes, probability: said.yes, chosen: said.answer },
				{ label: t.no, probability: 1 - said.yes, chosen: !said.answer }
			];
		case 'choice':
			return said.options.map((o) => ({
				label: o.option,
				probability: o.probability,
				chosen: o.option === said.option
			}));
		case 'scale': {
			const levels = question?.kind.type === 'scale' ? question.kind.levels : [];
			return said.levels.map((probability, i) => ({
				label: levels[i] ?? String(i + 1),
				probability,
				chosen: i + 1 === said.level
			}));
		}
	}
}

/** Index into `pieces` matching a `PieceRef` from a combined answer, or -1 if not found. */
export function findPiecePlace(pieces: readonly PieceRead[], ref: PieceRef): number {
	return pieces.findIndex(({ piece }) => samePieceRef(piece, ref));
}

/** Whether two `PieceRef` values refer to the same piece of a source. */
export function samePieceRef(a: PieceRef, b: PieceRef): boolean {
	if (a.kind !== b.kind) return false;
	switch (a.kind) {
		case 'whole':
			return true;
		case 'page':
			return b.kind === 'page' && a.number === b.number && (a.half ?? null) === (b.half ?? null);
		case 'passage':
			return b.kind === 'passage' && a.number === b.number;
		case 'chapter':
			return b.kind === 'chapter' && a.number === b.number && (a.part ?? null) === (b.part ?? null);
		case 'segment':
			return b.kind === 'segment' && a.index === b.index;
		case 'turns':
			return b.kind === 'turns' && a.number === b.number;
	}
}

/** Strip and pager items for a source's pieces; quick decision pieces are never marked reviewed. */
export function pieceStripItems(
	pieces: readonly PieceRead[],
	m: Messages,
	online = false,
	pageLabels?: ReadonlyArray<string | undefined>
): StripItem[] {
	return pieces.map((p, place) => ({
		index: p.index,
		label: pieceName({ piece: p.piece, page_label: pageLabels?.[p.index] }, m, online),
		number: pieceNumber(p.piece, place, m),
		done: false
	}));
}

/** Start offset of a piece in milliseconds on its recording's clock, or 0 for non-segments. */
export function pieceOffsetMs(piece: PieceRef | undefined): number {
	return piece?.kind === 'segment' ? Number(piece.start_ms) : 0;
}

/** The `FileDecision` for `sourceId` inside a `DecisionView`, or null if absent. */
export function decisionForSource(
	view: DecisionView | null,
	sourceId: string
): FileDecision | null {
	if (!view) return null;
	const at = view.sort.files.findIndex((f) => f.source_id === sourceId);
	return at >= 0 ? (view.decisions[at] ?? null) : null;
}

/** Siglum letter for a set-up in a multi-setup comparison: A, B, C, ... */
export function setupSiglum(index: number): string {
	return String.fromCharCode(65 + index);
}
