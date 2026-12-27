// Search in the review: words found in a document's text as the researcher reads it, ignoring
// capitals, accents, Arabic vowel marks and the way a letter is drawn, any run of spaces or line
// breaks matching one space, and so do the tags of a table a model wrote in HTML. Matches are
// given in the text's own offsets, so they can be marked where they stand.

import { blanked, shown } from './tableTags.js';

/** Where words were found: `[start, end)` in the text searched. */
export interface Match {
	start: number;
	end: number;
}

/** A text folded for matching, each unit of it tied back to the stretch of the text it came
 * from. */
interface Folded {
	text: string;
	from: number[];
	to: number[];
}

const MARKS = /\p{M}/gu;
/** White space as Rust knows it, which counts one line break more. */
const SPACE = /[\s\u0085]/u;
/** What stands inside a word without being a letter of it: accents and vowel marks, also in the
 * shapes of their own a PDF may store (`ﱠ`), what shows nothing, and the stroke that stretches an
 * Arabic word (`joined` in crates/core/src/letters.rs). */
const JOINED =
	/[\p{M}\u00AD\u037A\u0640\u180E\u200B-\u200F\u202A-\u202E\u2060-\u206F\uFC5E-\uFC63\uFCF2-\uFCF4\uFE70-\uFE7F\uFEFF]/u;
/** A letter or figure stored as it is drawn rather than as the one it is: raised (`XIXᵉ`) or
 * lowered, joined to the next (`ﬁ`, `ĳ`), Arabic or Hebrew in the shapes a PDF may keep, or as wide
 * as a Chinese character (`drawn` in crates/search/src/fold.rs). */
const DRAWN =
	/[\u00AA\u00BA\u0132\u0133\u01C4-\u01CC\u01F1-\u01F3\u02B0-\u02B8\u02E0-\u02E4\u1D2C-\u1D6A\u1D78\u1D9B-\u1DBF\u2071\u207F\u2090-\u209C\u2C7C\u2C7D\uFB00-\uFDFF\uFE80-\uFEFC\uFF10-\uFF19\uFF21-\uFF3A\uFF41-\uFF5A]/u;

/**
 * Folds a text for matching. Built in arrays rather than by adding to a string, and asking
 * whether the last character was a space rather than reading the string's end, so the text of
 * a three-hour recording folds in milliseconds rather than a second (measured in
 * docs/decisions/2026-11-28-text-size.md); a plain ASCII character needs no decomposing.
 */
function fold(text: string): Folded {
	const chars: string[] = [];
	const from: number[] = [];
	const to: number[] = [];
	let afterSpace = false;
	let i = 0;
	for (const ch of blanked(text)) {
		const next = i + ch.length;
		const code = ch.charCodeAt(0);
		const ascii = code < 0x80;
		if (!ascii && JOINED.test(ch)) {
			// A mark on its own (a vowel mark, an accent typed apart) belongs to the letter before, as
			// does what shows nothing.
			if (to.at(-1) === i) to[to.length - 1] = next;
		} else if (ascii ? code === 32 || (code >= 9 && code <= 13) : SPACE.test(ch)) {
			// A run of white space is one space.
			if (afterSpace) to[to.length - 1] = next;
			else {
				chars.push(' ');
				from.push(i);
				to.push(next);
				afterSpace = true;
			}
		} else {
			const letters = ascii
				? ch.toLowerCase()
				: ch
						.normalize(DRAWN.test(ch) ? 'NFKD' : 'NFD')
						.replace(MARKS, '')
						.toLowerCase()
						.replace('ſ', 's');
			chars.push(letters);
			// Unit by unit, as a place in the folded text is counted: an emoji or a letter of Adlam
			// takes two.
			for (let unit = 0; unit < letters.length; unit++) {
				from.push(i);
				to.push(next);
			}
			afterSpace = false;
		}
		i = next;
	}
	return { text: chars.join(''), from, to };
}

/** The query as it is matched: folded, without space at either end. */
export function folded(query: string): string {
	return fold(query).text.trim();
}

/** Whether a query is long enough to search for: two letters at least. */
export function searchable(query: string): boolean {
	return [...folded(query)].length >= 2;
}

const WORD = /[\p{L}\p{N}]/u;

/** Whether the folded query is a word of two letters, which is found only standing on its own,
 * as the project's search finds it (docs/specification.md, *Project search*): inside longer
 * words (*of* in *office*) it would be found on nearly every line. */
function standsAlone(needle: string): boolean {
	const chars = [...needle];
	return chars.length === 2 && chars.every((c) => WORD.test(c));
}

/** Whether a place in a folded text is between two words, on the side asked. */
const apart = {
	before: (text: string, at: number) =>
		!WORD.test([...text.slice(Math.max(0, at - 2), at)].at(-1) ?? ''),
	after: (text: string, at: number) => !WORD.test(String.fromCodePoint(text.codePointAt(at) ?? 32))
};

/** Every place `query` is found in `text`, in order, none overlapping. */
export function find(text: string, query: string): Match[] {
	const needle = folded(query);
	if (!searchable(query)) return [];
	const hay = fold(text);
	const alone = standsAlone(needle);
	const out: Match[] = [];
	let at = hay.text.indexOf(needle);
	while (at >= 0) {
		const last = at + needle.length - 1;
		const bounded = !alone || (apart.before(hay.text, at) && apart.after(hay.text, last + 1));
		if (bounded) {
			const end = hay.to[last];
			out.push({ start: hay.from[at], end });
			let next = at + needle.length;
			while (next < hay.from.length && hay.from[next] < end) next += 1;
			at = hay.text.indexOf(needle, next);
		} else {
			at = hay.text.indexOf(needle, at + 1);
		}
	}
	return out;
}

/** A match with some of the words around it, on one line, cut at word boundaries. */
export function context(
	text: string,
	m: Match,
	around = 48
): { before: string; words: string; after: string } {
	const line = (s: string) => shown(s).replace(/\s+/g, ' ');
	text = blanked(text);
	let from = Math.max(0, m.start - around);
	let to = Math.min(text.length, m.end + around);
	if (from > 0) from = text.indexOf(' ', from) + 1 || from;
	if (to < text.length) to = text.lastIndexOf(' ', to) > m.end ? text.lastIndexOf(' ', to) : to;
	return {
		before: (from > 0 ? '…' : '') + line(text.slice(from, m.start)).trimStart(),
		words: line(text.slice(m.start, m.end)),
		after: line(text.slice(m.end, to)).trimEnd() + (to < text.length ? '…' : '')
	};
}

/** One piece of a source as it is searched: its text as the review shows it and, for a
 * recording, its timed lines. */
export interface Searched {
	index: number;
	text: string;
	/** Where the piece starts in the recording. */
	startMs: number;
	segments: { start_ms: number; text: string }[];
}

/** A match in one piece of a source. */
export interface Hit extends Match {
	/** The piece it is in. */
	index: number;
	/** Which match it is in that piece, from 0. */
	nth: number;
	/** In a recording, when the line it is in begins, from the piece's start; null when the
	 * line cannot be told (the text was corrected into other words). */
	lineMs: number | null;
}

/** Every match in a source's pieces, piece after piece. In a recording, each match is tied to
 * the timed line it is in when the lines hold as many matches as the text. */
export function search(pieces: Searched[], query: string): Hit[] {
	if (!searchable(query)) return [];
	const out: Hit[] = [];
	for (const p of pieces) {
		const found = find(p.text, query);
		const lines = p.segments.flatMap((s) => find(s.text, query).map(() => Number(s.start_ms)));
		const timed = lines.length === found.length;
		found.forEach((m, nth) =>
			out.push({ ...m, index: p.index, nth, lineMs: timed ? (lines[nth] ?? null) : null })
		);
	}
	return out;
}
