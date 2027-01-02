// The parts of a source that a text's review turns through, and what each set-up read of them.
// The set-ups of a comparison made from finished work may have cut one recording at different
// lengths, so a piece's number says nothing of what it holds in another set-up: what stands side
// by side is what was read of the same page, or of the same minutes.

import type { PieceRef } from './bindings/PieceRef.js';
import type { PieceView } from './bindings/PieceView.js';
import type { SetupId } from './bindings/SetupId.js';
import { pieceAt } from './pieces.js';

/** One part of the source: its number in the review, and the set-ups' readings of it, that of
 * the set-up whose text is shown first. */
export interface ReviewPart {
	index: number;
	views: PieceView[];
}

/** Whether two pieces hold the same part of the source, whatever their numbers. */
export function samePart(a: PieceRef, b: PieceRef): boolean {
	switch (a.kind) {
		case 'segment':
			return b.kind === 'segment' && a.start_ms === b.start_ms && a.end_ms === b.end_ms;
		case 'page':
			return b.kind === 'page' && a.number === b.number && a.half === b.half;
		case 'turns':
			return b.kind === 'turns' && a.first === b.first && a.last === b.last;
		case 'passage':
			return b.kind === 'passage' && a.number === b.number;
		case 'chapter':
			return b.kind === 'chapter' && a.number === b.number && (a.part ?? null) === (b.part ?? null);
		case 'whole':
			return b.kind === 'whole';
	}
}

/** The source as the set-up shown first (`lead`) cut it, each part with every reading of it: a
 * set-up that failed on the whole file failed on each. While `lead` has no piece, the others'
 * by their numbers. */
export function partsOf(views: PieceView[], lead: SetupId | undefined): ReviewPart[] {
	const own = views.filter((v) => v.setup_id === lead);
	if (own.length === 0) {
		const numbers = [...new Set(views.map((v) => v.index))].sort((a, b) => a - b);
		return numbers.map((index) => ({ index, views: views.filter((v) => v.index === index) }));
	}
	const others = views.filter((v) => v.setup_id !== lead);
	const readings = (part: PieceView) =>
		others.filter((v) => samePart(v.piece, part.piece) || v.piece.kind === 'whole');
	return own
		.sort((a, b) => a.index - b.index)
		.map((part) => ({ index: part.index, views: [part, ...readings(part)] }));
}

/** Where a set-up that has no reading of `part` but read the source holds its first moment: the
 * number of its own piece. Null for one that read the part, or nothing yet. */
export function cutOtherwise(
	views: PieceView[],
	part: ReviewPart | undefined,
	setup: SetupId
): number | null {
	if (!part || part.views.some((v) => v.setup_id === setup)) return null;
	const shown = part.views[0]?.piece;
	const from = shown?.kind === 'segment' ? shown.start_ms : 0;
	return (
		pieceAt(
			views.filter((v) => v.setup_id === setup),
			from
		)?.index ?? null
	);
}
