// The tables a model writes in HTML, read in a page's text as the exported files read them
// (`crates/export/src/html_table.rs`, whose cases are this module's tests), so that the review
// sets them as tables. The text stays whole: its tags and all that a table does not show stand in
// the page, hidden, because the review counts a place in the text by the characters before it.

import { directionOf, RIGHT_TO_LEFT, type Line } from './apparatus.js';
import { decoded } from './entities.js';
import { BREAKS, tags, type Tag } from './tableTags.js';

/** Words of a text, all in one place of variation or in none. */
type Part = Line['parts'][number];

/** `[start, end)` in the text. */
interface Span {
	start: number;
	end: number;
}

/** A cell, or the caption, as it stands in the text: its words, between its tags. */
interface Cell extends Span {
	heading: boolean;
	/** How many columns and rows it covers. */
	columns: number;
	rows: number;
	/** The tags among its words. */
	marks: Tag[];
}

/** A table in the text, from its first tag to its last. */
export interface Table extends Span {
	caption: Cell | null;
	/** The cells that start on each row, from left to right. */
	rows: Cell[][];
	width: number;
}

/** The most columns a table may have: Word opens no wider one, and a page holds none. */
const WIDEST = 63;

/** The tags that open or close a row, a cell or the caption. Any other in a cell is of its words. */
const PARTS = new Set(['table', 'caption', 'thead', 'tbody', 'tfoot', 'tr', 'th', 'td']);

/** The tables of `text`, in order. What is not surely one is left as written: a table inside
 * another, words that stand in no cell, a caption that is not on top. */
export function tablesIn(text: string): Table[] {
	const found = tags(text);
	const closed = closings(found);
	const out: Table[] = [];
	let next = 0;
	while (next < found.length) {
		if (found[next].closing || found[next].name !== 'table') {
			next++;
			continue;
		}
		// Left as written, it is passed over whole: a table inside it is not read alone.
		const end = closed.get(next);
		const read = reading(text, found, next, end);
		if (read) out.push(read.table);
		next = (read ? read.last : (end ?? next)) + 1;
	}
	return out;
}

/** For each tag that opens a table, the one that closes it, when one does. */
function closings(found: Tag[]): Map<number, number> {
	const closed = new Map<number, number>();
	const open: number[] = [];
	found.forEach((tag, i) => {
		if (tag.name !== 'table') return;
		if (!tag.closing) open.push(i);
		else {
			const opened = open.pop();
			if (opened !== undefined) closed.set(opened, i);
		}
	});
	return closed;
}

/** The table that tag `first` opens and `end` closes, and the last tag it takes; null for what is
 * left as written. Never closed, as in an answer cut short, it ends with its last whole row. */
function reading(
	text: string,
	found: Tag[],
	first: number,
	end: number | undefined
): { table: Table; last: number } | null {
	const rows: Cell[][] = [];
	let caption: Cell | null = null;
	/** The cell or the caption the words read now belong to. */
	let inside: Cell | null = null;
	let rowOpen = false;
	let heading = false;
	let whole = { last: first, rows: 0 };
	for (let i = first + 1; i <= (end ?? found.length - 1); i++) {
		const tag = found[i];
		const stray = !inside && text.slice(found[i - 1].end, tag.start).trim() !== '';
		const under = tag.name === 'caption' && !tag.closing && (caption || rows.length > 0);
		if (stray || under || (tag.name === 'table' && i !== end)) {
			if (end !== undefined) return null;
			break;
		}
		if (inside && PARTS.has(tag.name)) {
			inside.end = tag.start;
			inside = null;
		}
		if (tag.name === 'caption' && !tag.closing) {
			caption = { start: tag.end, end: tag.end, heading: false, columns: 1, rows: 1, marks: [] };
			inside = caption;
		} else if (tag.name === 'thead' || tag.name === 'tbody' || tag.name === 'tfoot') {
			heading = tag.name === 'thead' && !tag.closing;
			rowOpen = false;
		} else if (tag.name === 'tr') {
			if (!tag.closing) rows.push([]);
			rowOpen = !tag.closing;
			if (tag.closing) whole = { last: i, rows: rows.length };
		} else if ((tag.name === 'td' || tag.name === 'th') && !tag.closing) {
			if (!rowOpen) rows.push([]);
			rowOpen = true;
			inside = {
				start: tag.end,
				end: tag.end,
				heading: heading || tag.name === 'th',
				columns: span(tag.attributes, 'colspan'),
				rows: span(tag.attributes, 'rowspan'),
				marks: []
			};
			rows[rows.length - 1].push(inside);
		} else if (inside) inside.marks.push(tag);
	}
	if (end === undefined) rows.length = whole.rows;
	const last = end ?? whole.last;
	const kept = withoutEmpty(rows);
	const width = placed(kept);
	if (width === null) return null;
	const at = { start: found[first].start, end: found[last].end };
	return { table: { ...at, caption, rows: kept, width }, last };
}

/** The rows that hold a cell. One without any, as stands under cells that each cover two rows, is
 * none, and the cells above that cover it cover one less. */
function withoutEmpty(rows: Cell[][]): Cell[][] {
	const kept: Cell[][] = [];
	for (const row of rows) {
		if (row.length > 0) {
			kept.push(row);
			continue;
		}
		kept.forEach((cells, above) => {
			for (const cell of cells) if (above + cell.rows > kept.length) cell.rows--;
		});
	}
	return kept;
}

/** Gives each cell the columns and rows it covers in the table, never another's, and says how many
 * columns there are; null without a cell, or with too many columns. */
function placed(rows: Cell[][]): number | null {
	// For each column, how many rows from this one on are taken by a cell.
	const taken: number[] = [];
	for (const [y, row] of rows.entries()) {
		let column = 0;
		for (const cell of row) {
			while (taken[column] > 0) column++;
			// It stops where a cell of a row above still stands.
			const after = taken.findIndex((rows, at) => at >= column && rows > 0);
			if (after >= 0) cell.columns = Math.min(cell.columns, after - column);
			if (column + cell.columns > WIDEST) return null;
			const below = rows.length - y;
			cell.rows = cell.rows === 0 ? below : Math.min(cell.rows, below);
			for (let i = 0; i < cell.columns; i++) taken[column + i] = cell.rows;
			column += cell.columns;
		}
		taken.forEach((rows, at) => (taken[at] = Math.max(0, rows - 1)));
	}
	return rows.length > 0 ? taken.length : null;
}

/** How many columns or rows a cell says it covers: one when it says nothing, and 0 for all the
 * rows left (`rowspan="0"`). */
function span(attributes: string, name: 'colspan' | 'rowspan'): number {
	const said = new RegExp(`${name}\\s*=[\\s"']*(\\d+)`, 'i').exec(attributes);
	const value = said ? Math.min(Number(said[1]), 10_000) : 1;
	return value === 0 && name === 'colspan' ? 1 : value;
}

/** Characters of a cell or between two, in the order of the text. */
export type Run =
	/** Words shown, `newLine` where they start a line of the cell. */
	| { kind: 'words'; part: Part; newLine: boolean }
	/** Tags, and the spaces between them, kept in the page and hidden. `entry`: a place of
	 * variation that has nothing else to be shown by. */
	| { kind: 'hidden'; text: string; entry: number | null };

/** A cell as the review sets it. */
export interface ShownCell {
	heading: boolean;
	columns: number;
	rows: number;
	/** The way its words read; none for a number, which takes the table's. */
	direction: 'rtl' | 'ltr' | undefined;
	runs: Run[];
}

/** A table as the review sets it: together, its runs are the stretch of the text it stands in. */
export interface ShownTable {
	caption: ShownCell | null;
	rows: ShownCell[][];
	/** Whether its first column is on the right: most of its letters are of a script read so. */
	fromTheRight: boolean;
}

/** A stretch of a text as the review sets it: words as written, or a table. */
export type Piece = { words: Part[]; table?: undefined } | { table: ShownTable; words?: undefined };

/** A stretch of the text all shown or all hidden, and the parts of the text it takes. */
interface Stretch extends Span {
	shown: boolean;
	/** Whether it starts a line of its cell, after another. */
	newLine: boolean;
	parts: Part[];
}

/** The text of some parts, joined. */
export function textOf(parts: Part[]): string {
	return parts.map((part) => part.text).join('');
}

/** The text made of `parts`, cut at its tables; null when it holds none. */
export function piecesOf(parts: Part[]): Piece[] | null {
	const text = textOf(parts);
	const found = tablesIn(text);
	if (found.length === 0) return null;
	const stretches: Stretch[] = [];
	const add = (start: number, end: number, shown: boolean, newLine = false): Stretch => {
		const stretch = { start, end, shown, newLine, parts: [] };
		stretches.push(stretch);
		return stretch;
	};
	const pieces: (() => Piece)[] = [];
	let from = 0;
	const words = (end: number) => {
		if (end <= from) return;
		const stretch = add(from, end, true);
		pieces.push(() => ({ words: stretch.parts }));
	};
	for (const table of found) {
		words(table.start);
		// The line it stands on ends with it.
		const end = table.end + (text[table.end] === '\n' ? 1 : 0);
		let at = table.start;
		let said = '';
		const last = table.rows.at(-1)?.at(-1);
		const set = (cell: Cell): (() => ShownCell) => {
			const own = [add(at, cell.start, false)];
			let words = '';
			for (const { start, end, shown, newLine } of linesOf(text, cell)) {
				own.push(add(start, end, shown, newLine));
				if (shown) words += decoded(text.slice(start, end));
			}
			said += words;
			at = cell.end;
			// What follows the last cell stands in it, there being no other to hold it.
			if (cell === last) own.push(add(at, end, false));
			const { heading, columns, rows } = cell;
			const direction = directionOf([{ text: words, entry: null }]);
			return () => ({ heading, columns, rows, direction, runs: own.flatMap(runsOf) });
		};
		const caption = table.caption && set(table.caption);
		const rows = table.rows.map((row) => row.map(set));
		const fromTheRight = readsFromTheRight(said);
		pieces.push(() => ({
			table: {
				caption: caption && caption(),
				rows: rows.map((row) => row.map((cell) => cell())),
				fromTheRight
			}
		}));
		from = end;
	}
	words(text.length);
	deal(parts, stretches);
	return pieces.map((piece) => piece());
}

/** The words of a cell line by line, and the tags among them, hidden. A line of the text is one
 * of the cell's too, and an empty line none. */
function linesOf(text: string, cell: Cell): Omit<Stretch, 'parts'>[] {
	const out: Omit<Stretch, 'parts'>[] = [];
	let from = cell.start;
	let said = false;
	let ended = false;
	const words = (end: number) => {
		while (from < end) {
			const cut = text.slice(from, end).indexOf('\n');
			const to = cut < 0 ? end : from + cut + 1;
			const blank = text.slice(from, to).trim() === '';
			out.push({ start: from, end: to, shown: true, newLine: said && ended && !blank });
			said ||= !blank;
			ended = cut >= 0 || (ended && blank);
			from = to;
		}
	};
	for (const tag of cell.marks) {
		words(tag.start);
		out.push({ start: tag.start, end: tag.end, shown: false, newLine: false });
		ended ||= BREAKS.has(tag.name);
		from = tag.end;
	}
	words(cell.end);
	// An empty cell still has a place where another text may add words.
	if (out.length === 0) out.push({ start: from, end: from, shown: true, newLine: false });
	return out;
}

/** Gives each stretch its parts of the text, cut where it ends. Words another text adds go with
 * the words they touch, rather than with a tag. */
function deal(parts: Part[], stretches: Stretch[]): void {
	let at = 0;
	let next = 0;
	for (const { text, entry } of parts) {
		if (text === '') {
			if (entry === null) continue;
			const touching = stretches.filter((s) => s.start <= at && at <= s.end);
			(touching.find((s) => s.shown) ?? touching[0])?.parts.push({ text, entry });
			continue;
		}
		const end = at + text.length;
		while (stretches[next]?.end <= at) next++;
		for (let i = next; i < stretches.length && stretches[i].start < end; i++) {
			const [from, to] = [Math.max(at, stretches[i].start), Math.min(end, stretches[i].end)];
			if (from < to) stretches[i].parts.push({ text: text.slice(from - at, to - at), entry });
		}
		at = end;
	}
	// A place of variation with none of its words shown, as a tag alone is, keeps one mark.
	const seen = new Set<number | null>([null]);
	const shows = (s: Stretch, part: Part) => s.shown || part.text === '';
	for (const s of stretches) for (const p of s.parts) if (shows(s, p)) seen.add(p.entry);
	for (const s of stretches) {
		if (s.shown) continue;
		s.parts = s.parts.map((part) => {
			if (part.text === '') return part;
			const only = !seen.has(part.entry);
			seen.add(part.entry);
			return { text: part.text, entry: only ? part.entry : null };
		});
	}
}

function runsOf({ shown, newLine, parts }: Stretch): Run[] {
	return parts.map((part, i) =>
		shown || part.text === ''
			? { kind: 'words', part, newLine: newLine && i === 0 }
			: { kind: 'hidden', ...part }
	);
}

/** Whether most letters of a table's words are of a script read from right to left, as the files
 * ask. */
function readsFromTheRight(words: string): boolean {
	const letters = words.match(/\p{L}/gu) ?? [];
	return letters.filter((letter) => RIGHT_TO_LEFT.test(letter)).length * 2 > letters.length;
}

/** Lines of the text set together: one alone, or those a table runs over, cut at the table. */
export interface Block {
	lines: Line[];
	pieces: Piece[] | null;
}

/** The lines of a text, those a table runs over set together. */
export function blocksOf(lines: Line[]): Block[] {
	const texts = lines.map((line) => textOf(line.parts));
	const found = tablesIn(texts.join('\n'));
	const out: Block[] = [];
	let start = 0;
	for (let first = 0; first < lines.length;) {
		let after = first + 1;
		let end = start + texts[first].length;
		let table = found[0];
		while (table && table.start < end) {
			while (end < table.end) end += 1 + texts[after++].length;
			found.shift();
			table = found[0];
		}
		const own = lines.slice(first, after);
		const parts = own.flatMap((line, i): Part[] =>
			i === 0 ? line.parts : [{ text: '\n', entry: null }, ...line.parts]
		);
		out.push({
			lines: own,
			pieces: piecesOf(parts) ?? (own.length > 1 ? [{ words: parts }] : null)
		});
		start = end + 1;
		first = after;
	}
	return out;
}
