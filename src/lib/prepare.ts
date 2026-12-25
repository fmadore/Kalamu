// A photograph's preparation as New job's *Turn or crop…* edits it (#53): the page turned by
// quarter turns, the part kept and the fold, in fractions of the page as turned, which is what
// the researcher sees and points at. The engine keeps it in ten-thousandths
// (`kalamu_core::prepared`) and decides everything about it; this only turns the draft into
// that and back, and keeps the crop on the same part of the photograph when the page is turned.

import type { Preparation } from './bindings/Preparation.js';
import type { PreparedPage } from './bindings/PreparedPage.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Rotation } from './pdf.js';
import { turnBox, type Box } from './regions.js';

/** The whole of a side in the engine's units. */
const WHOLE = 10_000;
/** The least a crop keeps of the page each way, as the engine checks it. */
export const MIN_KEPT = 0.1;
/** The nearest a fold may stand to the kept part's edges. */
export const FOLD_MARGIN = 0.05;

/** A preparation being edited, in fractions of the page as turned. */
export interface Draft {
	/** Quarter turns clockwise, 0 to 3. */
	turns: number;
	/** The part kept; `null` keeps the whole page. */
	crop: Box | null;
	/** Where the kept part is split, as a share of its width; `null` reads it as one page. */
	fold: number | null;
}

/** A source's preparations as now kept, by its id. */
export interface Kept {
	source: string;
	prepared: PreparedPage[];
}

const units = (fraction: number) => Math.round(Math.min(Math.max(fraction, 0), 1) * WHOLE);

/** The page as photographed: not turned, not cropped, split in the middle only where the
 * file's spreads are split and it is one. */
export function photographed(splitByDefault: boolean): Draft {
	return { turns: 0, crop: null, fold: splitByDefault ? 0.5 : null };
}

/** A kept preparation as a draft; without one, the page as photographed. */
export function toDraft(kept: Preparation | null, splitByDefault: boolean): Draft {
	if (!kept) return photographed(splitByDefault);
	const crop = kept.crop
		? {
				x: kept.crop[0] / WHOLE,
				y: kept.crop[1] / WHOLE,
				width: (kept.crop[2] - kept.crop[0]) / WHOLE,
				height: (kept.crop[3] - kept.crop[1]) / WHOLE
			}
		: null;
	return { turns: kept.turns % 4, crop, fold: kept.fold === null ? null : kept.fold / WHOLE };
}

/** What a draft is kept as. The page as photographed is kept as nothing at all, so that the
 * engine forgets the page's preparation rather than keeping one that does nothing. A spread
 * explicitly kept whole (unticking *Two pages side by side* without turning or cropping) sets
 * `keep_whole: true` so the engine persists it and overrides `split_spreads`. */
export function toPreparation(draft: Draft, splitByDefault: boolean): Preparation {
	if (sameDraft(draft, photographed(splitByDefault))) return { turns: 0, crop: null, fold: null };
	const turns = ((draft.turns % 4) + 4) % 4;
	const crop = draft.crop
		? ([
				units(draft.crop.x),
				units(draft.crop.y),
				units(draft.crop.x + draft.crop.width),
				units(draft.crop.y + draft.crop.height)
			] as [number, number, number, number])
		: null;
	const fold = draft.fold === null ? null : units(draft.fold);
	const keep_whole = splitByDefault && fold === null && turns === 0 && crop === null;
	return keep_whole ? { turns, crop, fold, keep_whole: true } : { turns, crop, fold };
}

/** What a draft applies to other pages or photographs in a batch: an active fold (even 50% on a
 * spread) stays an explicit fold instead of resetting the target pages, while unticking *Two
 * pages* on a spread keeps the target spreads whole. */
export function batchPreparation(draft: Draft, fromSplitByDefault: boolean): Preparation {
	return draft.fold !== null
		? toPreparation(draft, false)
		: toPreparation(draft, fromSplitByDefault);
}

/** Whether two drafts would be kept as the same preparation. */
export function sameDraft(a: Draft, b: Draft): boolean {
	const near = (x: number, y: number) => units(x) === units(y);
	const sameCrop =
		a.crop === null || b.crop === null
			? a.crop === b.crop
			: near(a.crop.x, b.crop.x) &&
				near(a.crop.y, b.crop.y) &&
				near(a.crop.width, b.crop.width) &&
				near(a.crop.height, b.crop.height);
	const sameFold = a.fold === null || b.fold === null ? a.fold === b.fold : near(a.fold, b.fold);
	return a.turns % 4 === b.turns % 4 && sameCrop && sameFold;
}

/** The draft turned a quarter clockwise (`1`) or anticlockwise (`-1`): the crop turned with
 * the page, so it still keeps the same part of the photograph. */
export function turnDraft(draft: Draft, by: 1 | -1): Draft {
	const turns = (((draft.turns + by) % 4) + 4) % 4;
	const crop = draft.crop ? turnBox(draft.crop, (by === 1 ? 90 : 270) as Rotation) : null;
	return { ...draft, turns, crop };
}

/** The rotation the page is drawn at for a draft. */
export function rotationOf(draft: Draft): Rotation {
	return ((draft.turns % 4) * 90) as Rotation;
}

/** A crop the engine would keep: at least a tenth of the page each way, on the page. */
export function keepsEnough(box: Box): boolean {
	return (
		box.width >= MIN_KEPT - 1e-9 &&
		box.height >= MIN_KEPT - 1e-9 &&
		box.x >= -1e-9 &&
		box.y >= -1e-9 &&
		box.x + box.width <= 1 + 1e-9 &&
		box.y + box.height <= 1 + 1e-9
	);
}

/** A fold kept between its margins. */
export function foldWithin(fold: number): number {
	return Math.min(Math.max(fold, FOLD_MARGIN), 1 - FOLD_MARGIN);
}

/** The crop a researcher starts from when they ask for one: a margin of a twentieth all
 * round, so the box's edges can be seen and taken. */
export function firstCrop(): Box {
	return { x: 0.05, y: 0.05, width: 0.9, height: 0.9 };
}

/** A source's pages the researcher prepared, as the engine attached them: not those only turned
 * upright because their file says they lie on a side, which are shown as photographed. */
function byHand(source: SourceFile | null | undefined): PreparedPage[] {
	return (source?.prepared ?? []).filter(
		(p) =>
			!p.by_file &&
			(p.preparation.turns % 4 !== 0 ||
				p.preparation.crop ||
				p.preparation.fold !== null ||
				!!p.preparation.keep_whole)
	);
}

/** How many pages of a source the researcher prepared. */
export function preparedPages(source: SourceFile | null | undefined): number {
	return byHand(source).length;
}

/** The numbers of a source's pages the researcher prepared, found as the engine finds them
 * (`SourceFile::prepared_page`): by each page's file and frame. */
export function preparedPageNumbers(source: SourceFile | null | undefined): Set<number> {
	const kept = byHand(source);
	const numbers = new Set<number>();
	if (!source || kept.length === 0) return numbers;
	const pages = source.pages ?? [];
	if (pages.length === 0) {
		for (const p of kept) if (p.sha256 === source.sha256) numbers.add(p.frame);
		return numbers;
	}
	let first = 1;
	for (const page of pages) {
		const frames = Math.max(page.frames, 1);
		for (const p of kept) {
			if (p.sha256 === page.sha256 && p.frame >= 1 && p.frame <= frames) {
				numbers.add(first + p.frame - 1);
			}
		}
		first += frames;
	}
	return numbers;
}

/** Whether a source's pages can be prepared: an image or a document of images, not text frozen
 * from an earlier result. */
export function preparable(source: SourceFile | null | undefined): boolean {
	return !!source && source.kind === 'image' && !source.derived_from;
}
