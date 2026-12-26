// A reading chosen in the review, taken into the text shown as a correction: the words of the
// place it reads differently are replaced by it, the rest of the text left as it was.

import type { Entry } from './apparatus.js';
import { tags, tagsIn, type Tag } from './tableTags.js';

/** A space or tab: what stands between two words on a line. */
const SPACE = /[ \t\u00a0\u202f]/;
/** Punctuation that follows a word without a space in English (French spaces are kept). */
const CLOSING = /^[.,;:!?)\]}»”’…]/;

/** A place in a text, `[start, end)`. */
export interface Place {
	start: number;
	end: number;
}

/** A place in a text and the words put there. */
export interface Replaced extends Place {
	put: string;
}

/** `base` with `by` made to it. */
export function replace(base: string, by: Replaced): string {
	return base.slice(0, by.start) + by.put + base.slice(by.end);
}

/** Where `place` stands in the text once `by` is made to it; null when `by` changed the words
 * there, or put its own at that very place. */
export function placeAfter({ start, end }: Place, by: Replaced): Place | null {
	const added = by.start === by.end && by.put !== '';
	if (added && start === by.start && end === by.end) return null;
	if (end <= by.start) return { start, end };
	const moved = by.put.length - (by.end - by.start);
	return start >= by.end ? { start: start + moved, end: end + moved } : null;
}

type At = Pick<Entry, 'start' | 'end' | 'lemma'> & Partial<Pick<Entry, 'readings'>>;

/** Text `base` with `text` in place of entry `e`'s words, as [`readingIn`] puts it there. */
export function withReading(base: string, e: At, text: string): string {
	return replace(base, readingIn(base, e, text));
}

/**
 * What taking `text` at entry `e`, `[e.start, e.end)` in `base`, replaces. The entry's range may
 * end in punctuation shared by every reading and left out of them: that stays after the reading
 * taken. An empty reading leaves the words out with one of the spaces around them, so no double
 * space is left, nor a space at the start or end of a line or before punctuation. Words added
 * where the text had none stand apart from those around them, by the space or the line break
 * their witness has there. Where the entry runs over cells of a table written in HTML and the
 * reading does not say how the table is made, the cells stay and its words go into them.
 */
export function readingIn(base: string, e: At, text: string): Replaced {
	const range = base.slice(e.start, e.end);
	/** The words replaced: the range without the punctuation shared after them. */
	const words = range.startsWith(e.lemma) ? e.lemma : range;
	let start = Math.min(e.start, base.length);
	let end = start + words.length;
	const [head, rest] = [base.slice(0, start), base.slice(end)];
	const inTable = tags(base).length > 0;
	const cells = inTable ? tagsIn(words) : [];
	/** Whether two stretches would run into each other, no space nor tag between them. */
	const touch = (left: string, right: string) =>
		left !== '' &&
		right !== '' &&
		!(inTable ? /[\s>]$/ : /\s$/).test(left) &&
		!(inTable ? /^[\s<]/ : /^\s/).test(right);
	if (text === '') {
		if (words === '') return { start, end, put: '' };
		const spaceBefore = head.length > 0 && SPACE.test(head.slice(-1));
		const lineStart = head === '' || head.endsWith('\n');
		if (
			spaceBefore &&
			(rest === '' || rest.startsWith('\n') || SPACE.test(rest[0]) || CLOSING.test(rest))
		) {
			start -= 1;
		} else if (lineStart && rest.length > 0 && SPACE.test(rest[0])) {
			end += 1;
		}
		const joined = cells.length > 0 && touch(base.slice(0, start), base.slice(end));
		return { start, end, put: joined ? ' ' : '' };
	}
	const put = cells.length > 0 && tagsIn(text).length === 0 ? inCells(words, cells, text) : text;
	let [before, after] = ['', ''];
	if (e.start === e.end || cells.length > 0) {
		const spaces = e.readings?.find((r) => r.text === text)?.spaces;
		if (touch(head, put)) before = spaces?.[0] || ' ';
		if (touch(put, rest)) after = spaces?.[1] || ' ';
	}
	return { start, end, put: before + put + after };
}

/**
 * `lemma`, which runs over cells of a table by its tags `found`, with the words of `text` in place
 * of its own: each cell's, in order, when the reading parts them with bars, as the words of
 * several cells are shown. Where it had none, they go into its empty cells.
 */
function inCells(lemma: string, found: Tag[], text: string): string {
	const given = text.split('|').flatMap((words) => words.trim() || []);
	// What stands before each tag, and after the last.
	const stretches = [...found.map((tag) => tag.start), lemma.length].map((end, i) =>
		lemma.slice(found[i - 1]?.end ?? 0, end)
	);
	const isEmptyCell = (i: number) =>
		i > 0 && i < found.length && !found[i - 1].closing && /^t[dh]$/.test(found[i - 1].name);
	let slots = stretches.flatMap((words, i) => (words.trim() === '' ? [] : [i]));
	if (slots.length === 0) slots = stretches.flatMap((_, i) => (isEmptyCell(i) ? [i] : []));
	if (slots.length === 0) slots = [0];
	slots.forEach((slot, i) => {
		const last = i === slots.length - 1;
		stretches[slot] = (last ? given.slice(i).join(' ') : given[i]) ?? '';
	});
	return stretches
		.map((words, i) => (i === 0 ? '' : lemma.slice(found[i - 1].start, found[i - 1].end)) + words)
		.join('');
}
