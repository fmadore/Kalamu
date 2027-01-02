// The works a document cites, as the review shows them (#664): which references a page holds,
// which of a reference's parts are worth showing, why it should be read against its page, the
// next one to check, and where its words stand in a text. Rust gathers the references, words the
// doubts' kinds and makes the changes (`kalamu_core::bibliography`); nothing is decided here.

import type { CitedReference } from './bindings/CitedReference.js';
import type { Doubt } from './bindings/Doubt.js';
import type { FieldValue } from './bindings/FieldValue.js';
import type { PieceRef } from './bindings/PieceRef.js';
import type { ReferenceCell } from './bindings/ReferenceCell.js';
import type { ReferencePart } from './bindings/ReferencePart.js';
import type { ReferenceRow } from './bindings/ReferenceRow.js';
import type { Messages } from './i18n/index.js';
import { pieceNumber } from './pieces.js';
import { find } from './search.js';

/** What a page prints: the references that begin on it, in order, and the rows it holds of one
 * begun before it. */
export interface OnPage {
	begun: CitedReference[];
	rest: { reference: CitedReference; rows: ReferenceRow[] } | null;
}

/** The references of the page at `index` among the document's pieces. */
export function onPage(references: readonly CitedReference[], index: number): OnPage {
	const begun = references.filter((r) => r.rows[0]?.index === index);
	const before = references.find(
		(r) => r.rows[0]?.index !== index && r.rows.some((row) => row.index === index)
	);
	const rows = before?.rows.filter((row) => row.index === index) ?? [];
	return { begun, rest: before ? { reference: before, rows } : null };
}

/** The reference to check after the one of this key, or before it with a `delta` of -1; the
 * first of the page at `index`, or after it, when none is being read. Past the last comes the
 * first again; none when nothing is left to check. */
export function nextToCheck(
	references: readonly CitedReference[],
	from: string | null,
	delta: 1 | -1,
	index = 0
): CitedReference | null {
	const count = references.length;
	const at = references.findIndex((r) => r.key === from);
	// Not on one: the first of the page is the next, the last before it the one before.
	const first = references.findIndex((r) => (r.rows[0]?.index ?? 0) >= index);
	const page = first < 0 ? count : first;
	const start = at >= 0 ? at : delta > 0 ? page - 1 : page;
	for (let step = 1; step <= count; step++) {
		const one = references[(start + delta * step + count * 2) % count];
		if (one.to_check) return one;
	}
	return null;
}

/** A value as one line of text, as it is typed: names and other lists separated by semicolons. */
export function valueText(value: FieldValue): string {
	if (typeof value === 'string') return value;
	return (value as unknown[]).filter((v) => typeof v === 'string').join('; ');
}

/** A reference's words as printed, its rows one after the other. */
export const printedWords = (reference: CitedReference): string =>
	reference.rows.map((row) => row.printed.trim()).join(' ');

/** The part a doubt is about; none for one about the whole reference. */
export function doubtedPart(doubt: Doubt): ReferencePart | null {
	if ('part' in doubt) return doubt.part;
	return doubt.kind === 'unclassified' ? 'kind' : null;
}

/** What a reference of any kind has: shown to be filled in one that has nothing yet. */
const USUAL: ReferencePart[] = ['kind', 'authors', 'date', 'title', 'container'];

/** The parts of a reference shown, and how many empty ones are not: those that hold something,
 * those a doubt is about, those typed (one emptied can be put back), and the usual ones of a
 * reference with nothing in it; every one when `all` are asked for. What the model said it was
 * unsure of stands among the doubts, never as a part. */
export function shownCells(
	reference: CitedReference,
	all: boolean
): { cells: ReferenceCell[]; empty: number } {
	const parts = reference.cells.filter((cell) => cell.part !== 'doubt');
	const holds = (cell: ReferenceCell) => valueText(cell.value).trim() !== '';
	const doubted = new Set(reference.doubts.map(doubtedPart));
	const bare = !parts.some(holds);
	const wanted = (cell: ReferenceCell) =>
		holds(cell) ||
		cell.typed ||
		(cell.part !== undefined && (doubted.has(cell.part) || (bare && USUAL.includes(cell.part))));
	const cells = parts.filter((cell) => all || wanted(cell));
	return { cells, empty: parts.filter((cell) => !wanted(cell)).length };
}

/** A doubt in the interface's words; `label` names a part's column. */
export function doubtText(
	doubt: Doubt,
	label: (part: ReferencePart) => string,
	m: Messages
): string {
	const d = m.bibliography.doubt;
	switch (doubt.kind) {
		case 'said':
			return d.said(doubt.words);
		case 'missing':
			return d.missing(label(doubt.part));
		case 'unclassified':
			return d.unclassified;
		case 'repeated':
			return d.repeated(label(doubt.part));
		case 'unresolved':
			return d.unresolved(label(doubt.part));
		case 'not_printed':
			return d.notPrinted(label(doubt.part));
		case 'malformed':
			return d.malformed(label(doubt.part));
		case 'in_two':
			return d.inTwo(label(doubt.part));
		case 'several':
			return d.several;
		case 'gap':
			return d.gap(doubt.from, doubt.to);
		case 'start_missing':
			return d.startMissing;
		case 'end_missing':
			return d.endMissing;
	}
}

/** Where a row is printed, inside a sentence: "page 23", "passage 9", "chapter 2". */
export function placeName(row: { piece: PieceRef; index: number }, m: Messages): string {
	const number = pieceNumber(row.piece, row.index, m);
	if (row.piece.kind === 'page') return m.bibliography.page(number);
	if (row.piece.kind === 'chapter') return m.bibliography.chapter(number);
	return m.bibliography.passage(number);
}

/** The first words of a reference, which name it in a button or a message. */
export function startOf(printed: string, letters = 60): string {
	const words = printed.trim().split(/\s+/);
	let out = words[0] ?? '';
	for (const word of words.slice(1)) {
		if (out.length + 1 + word.length > letters) return `${out}…`;
		out += ` ${word}`;
	}
	return out;
}

/** The words of a reference as printed, each with where it starts, to choose the one another
 * reference begins at. */
export function wordsOf(printed: string): { word: string; at: number }[] {
	return [...printed.matchAll(/\S+/gu)].map((found) => ({ word: found[0], at: found.index }));
}

/** Where a reference stands in a text: its words as printed or, where the text does not have
 * them in one piece (a word cut at a line's end), its first ones. Null when it is not there. */
export function placeIn(text: string, printed: string): { start: number; end: number } | null {
	const words = wordsOf(printed);
	for (const count of [words.length, 10, 5]) {
		const last = words[Math.min(count, words.length) - 1];
		if (!last) return null;
		const [found] = find(text, printed.slice(0, last.at + last.word.length));
		if (found) return { start: found.start, end: found.end };
	}
	return null;
}
