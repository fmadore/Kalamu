// The tags of the tables that models write in HTML (Mistral OCR, Soma and LightOnOCR-3 do), found
// in a page's text by the rule the engine and the project's search follow
// (`crates/core/src/table_tags.rs`), whose cases are this module's tests; and a stretch of such a
// text as plain words, where it is copied or shown out of its table.

import { decoded, lettered } from './entities.js';

/** The tags that make a table. */
const TABLE = new Set('table caption colgroup col thead tbody tfoot tr th td'.split(' '));

/** Those that only format the words of a cell. */
const WORDS = new Set(
	'br p div li ul ol b strong i em u s span font small big center a'.split(' ')
);

/** Those that end a line in a cell. */
export const BREAKS = new Set(['br', 'p', 'div', 'li', 'ul', 'ol']);

/** A tag, `[start, end)` in the text, its `<` and `>` included. */
export interface Tag {
	start: number;
	end: number;
	/** Its name in small letters. */
	name: string;
	closing: boolean;
	/** What it says after its name, as written. */
	attributes: string;
}

/** Every tag a table may hold, in a stretch of a text known to hold one. A `<` in prose is no
 * tag. */
export function tagsIn(stretch: string): Tag[] {
	if (!stretch.includes('<')) return [];
	const out: Tag[] = [];
	for (const found of stretch.matchAll(/<(\/?)([a-z0-9]+)((?:[\s/][^<>]*)?)>/gi)) {
		const [whole, closing, written, attributes] = found;
		const name = written.toLowerCase();
		if (!TABLE.has(name) && !WORDS.has(name)) continue;
		const start = found.index;
		out.push({ start, end: start + whole.length, name, closing: closing !== '', attributes });
	}
	return out;
}

/** Every tag of a table in `text`; none when it holds no table. */
export function tags(text: string): Tag[] {
	const found = tagsIn(text);
	return found.some((tag) => tag.name === 'table') ? found : [];
}

/** Whether what stands at `at` in `text` is in a table. */
export function inTableAt(text: string, at: number): boolean {
	const before = tagsIn(text.slice(0, at)).filter((tag) => tag.name === 'table');
	return before.at(-1)?.closing === false;
}

/** Stands after a character an entity of a table names, once for each other character it is
 * written with: a mark that shows nothing, which whoever reads words passes over. */
const JOINER = '\u034f';

/** `text` as it is read, every word where it stood: a space for each character of its tables'
 * tags, so that none is taken for a word, and in a table an entity (`&amp;`) as the character it
 * names, then joiners, which `shown` leaves out. */
export function blanked(text: string): string {
	let out = '';
	let from = 0;
	let inTable = false;
	const read = (words: string) => (inTable && words.includes('&') ? named(words) : words);
	for (const tag of tags(text)) {
		out += read(text.slice(from, tag.start)) + ' '.repeat(tag.end - tag.start);
		if (tag.name === 'table') inTable = !tag.closing;
		from = tag.end;
	}
	return from === 0 ? text : out + read(text.slice(from));
}

function named(words: string): string {
	const read = lettered(words).map(({ text, stands }) => {
		if (stands === null) return text;
		return stands + (stands === ' ' ? ' ' : JOINER).repeat(text.length - stands.length);
	});
	return read.join('');
}

/** A stretch of a `blanked` text as a reader sees it. */
export function shown(stretch: string): string {
	return stretch.replaceAll(JOINER, '');
}

/** The words of a stretch of a table, a space for each of its tags, its entities as the characters
 * they name. */
export function wordsIn(stretch: string): string {
	let out = '';
	let from = 0;
	for (const tag of tagsIn(stretch)) {
		out += stretch.slice(from, tag.start) + ' ';
		from = tag.end;
	}
	return decoded(out + stretch.slice(from));
}

/**
 * A stretch of a text as plain lines, to be copied: a line for each row of a table, a tab between
 * two cells, as the text file has them. The stretch may start or end within a table, by its tags
 * or, for words of one cell, as `within` says. One that holds no part of a table is given as
 * written.
 */
export function inLines(stretch: string, within = false): string {
	const found = tagsIn(stretch);
	const first = found.find((tag) => TABLE.has(tag.name));
	if (!first && !within) return stretch;
	let out = '';
	let from = 0;
	/** Whether what is read now stands in a table, which the stretch may start within. */
	let inTable = !first || first.name !== 'table' || first.closing;
	/** Whether the row read now has a cell, which the stretch may start within too. */
	let cell =
		first !== undefined &&
		isCell(first) &&
		(first.closing || stretch.slice(0, first.start).trim() !== '');
	/** Whether a line has ended, and the next words start another. */
	let ended = false;
	const add = (words: string) => {
		if (words === '') return;
		if (ended && !/(^|\n)$/.test(out) && !words.startsWith('\n')) out += '\n';
		ended = false;
		out += words;
	};
	const read = (end: number) => {
		const written = stretch.slice(from, end);
		if (!inTable) return add(written);
		// HTML shows a run of spaces and line breaks as one space, and none at a cell's edges.
		const words = decoded(written).replace(/\s+/g, ' ');
		add(ended || /(^|\s)$/.test(out) ? words.trimStart() : words);
	};
	for (const tag of found) {
		read(tag.start);
		from = tag.end;
		if (!TABLE.has(tag.name)) {
			if (inTable && BREAKS.has(tag.name) && !ended && !/(^|\s)$/.test(out)) add(' ');
			continue;
		}
		if (inTable) out = out.replace(/ +$/, '');
		if (!isCell(tag)) {
			ended = true;
			cell = false;
			if (tag.name === 'table') inTable = !tag.closing;
		} else if (!tag.closing) {
			if (cell) add('\t');
			cell = true;
		}
	}
	read(stretch.length);
	return inTable ? out.trimEnd() : out;
}

function isCell(tag: Tag): boolean {
	return tag.name === 'td' || tag.name === 'th';
}

/** A stretch of a text as it is shown on one line: ` | ` between the words of two cells. */
export function onOneLine(stretch: string, within = false): string {
	const lines = inLines(stretch, within);
	if (lines === stretch) return stretch;
	const cells = lines.split(/[\t\n]/).map((words) => words.trim());
	return cells.filter((words) => words !== '').join(' | ');
}
