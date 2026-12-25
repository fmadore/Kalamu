// A reading chosen in the review, taken into the text shown as a correction: the words of the
// place it reads differently are replaced by it, the rest of the text left as it was.

import type { Entry } from './apparatus.js';
import { tags, tagsIn, type Tag } from './tableTags.js';

/** A space or tab: what stands between two words on a line. */
const SPACE = /[ \t\u00a0\u202f]/;
/** Punctuation that follows a word without a space in English (French spaces are kept). */
const CLOSING = /^[.,;:!?)\]}»”’…]/;

/**
 * Text `base` with `text` in place of entry `e`'s words, `[e.start, e.end)` in it. The entry's
 * range may end in punctuation shared by every reading and left out of them: that stays after
 * the reading taken. An empty reading leaves the words out with one of the spaces around them,
 * so no double space is left, nor a space at the start or end of a line or before punctuation.
 * Words added where the text had none stand apart from those around them, by the space or the
 * line break their witness has there. Where the entry runs over cells of a table written in HTML
 * and the reading does not say how the table is made, the cells stay and its words go into them.
 */
export function withReading(
	base: string,
	e: Pick<Entry, 'start' | 'end' | 'lemma'> & Partial<Pick<Entry, 'readings'>>,
	text: string
): string {
	const range = base.slice(e.start, e.end);
	const tail = range.startsWith(e.lemma) ? range.slice(e.lemma.length) : '';
	const replaced = tail === '' ? range : e.lemma;
	let head = base.slice(0, e.start);
	let rest = tail + base.slice(e.end);
	const inTable = tags(base).length > 0;
	const cells = inTable ? tagsIn(replaced) : [];
	/** Whether two stretches would run into each other, no space nor tag between them. */
	const touch = (left: string, right: string) =>
		left !== '' &&
		right !== '' &&
		!(inTable ? /[\s>]$/ : /\s$/).test(left) &&
		!(inTable ? /^[\s<]/ : /^\s/).test(right);
	if (text === '') {
		if (replaced !== '') {
			const spaceBefore = head.length > 0 && SPACE.test(head.slice(-1));
			const lineStart = head === '' || head.endsWith('\n');
			if (
				spaceBefore &&
				(rest === '' || rest.startsWith('\n') || SPACE.test(rest[0]) || CLOSING.test(rest))
			) {
				head = head.slice(0, -1);
			} else if (lineStart && rest.length > 0 && SPACE.test(rest[0])) {
				rest = rest.slice(1);
			}
			if (cells.length > 0 && touch(head, rest)) head += ' ';
		}
		return head + rest;
	}
	const put = cells.length > 0 && tagsIn(text).length === 0 ? inCells(replaced, cells, text) : text;
	if (e.start === e.end || cells.length > 0) {
		const spaces = e.readings?.find((r) => r.text === text)?.spaces;
		if (touch(head, put)) head += spaces?.[0] || ' ';
		if (touch(put, rest)) rest = (spaces?.[1] || ' ') + rest;
	}
	return head + put + rest;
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
