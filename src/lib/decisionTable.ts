// A quick decision's table of answers on its job's page: every number comes from Rust
// (`Engine::decision_table`, which `kalamu-cli text` prints too); this only sorts the rows and
// writes the numbers as the interface's language writes them.

import type { PieceRef } from './bindings/PieceRef.js';
import type { QuestionRead } from './bindings/QuestionRead.js';
import type { Said } from './bindings/Said.js';
import type { SourceDecisions } from './bindings/SourceDecisions.js';
import type { Question } from './bindings/Question.js';
import type { Messages } from './i18n/index.js';

/** What the rows are sorted by: the file's name, or one question's answer. */
export type SortKey = { by: 'file' } | { by: 'question'; key: string };

export type Direction = 'ascending' | 'descending';

export interface Sorting {
	key: SortKey;
	direction: Direction;
}

/** Whether `sorting` sorts by `key`. */
export function sortsBy(sorting: Sorting | null, key: SortKey): boolean {
	if (!sorting) return false;
	return keyOf(sorting.key) === keyOf(key);
}

/** A sort key as one string: `file`, or the question's key after `question:`. */
function keyOf(key: SortKey): string {
	return key.by === 'question' ? `question:${key.key}` : 'file';
}

/** The sorting after a click on `key`'s header: by it ascending, then descending, then
 * ascending again. */
export function nextSorting(sorting: Sorting | null, key: SortKey): Sorting {
	if (sortsBy(sorting, key) && sorting?.direction === 'ascending') {
		return { key, direction: 'descending' };
	}
	return { key, direction: 'ascending' };
}

/** `aria-sort` of a header. */
export function ariaSort(sorting: Sorting | null, key: SortKey): Direction | 'none' {
	return sorting && sortsBy(sorting, key) ? sorting.direction : 'none';
}

/** A file's answer to the question of `key`. */
export function answerOf(row: SourceDecisions, key: string): QuestionRead | undefined {
	return row.read.answers.find((a) => a.key === key);
}

/**
 * The values a row sorts by for one question, compared in order: a yes or no by its probability
 * of yes (so every yes comes before or after every no, the surest at either end); a choice by its
 * option, in the question's order, then by that option's probability; a scale by its mean level,
 * then by its level's probability.
 */
export function sortValues(said: Said, question: Question | undefined): number[] {
	switch (said.type) {
		case 'yes_no':
			return [said.yes];
		case 'choice': {
			const options = question?.kind.type === 'choice' ? question.kind.options : [];
			const place = options.findIndex((o) => o.id === said.option);
			return [place < 0 ? options.length : place, said.probability];
		}
		case 'scale':
			return [said.mean, said.probability];
	}
}

/** The rows in `sorting`'s order, the job's own when there is none. A file not answered yet
 * comes last whichever the direction; equal rows keep the job's order. */
export function sortRows(
	rows: SourceDecisions[],
	questions: Question[],
	sorting: Sorting | null
): SourceDecisions[] {
	if (!sorting) return rows;
	const sign = sorting.direction === 'ascending' ? 1 : -1;
	const placed = rows.map((row, i) => ({ row, i }));
	const key = sorting.key;
	if (key.by === 'file') {
		const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });
		placed.sort((a, b) => sign * collator.compare(a.row.file_name, b.row.file_name) || a.i - b.i);
		return placed.map((p) => p.row);
	}
	const question = questions.find((q) => q.key === key.key);
	const values = (row: SourceDecisions) => {
		const said = answerOf(row, key.key)?.said;
		return said ? sortValues(said, question) : null;
	};
	placed.sort((a, b) => {
		const x = values(a.row);
		const y = values(b.row);
		if (!x || !y) return (x ? -1 : y ? 1 : 0) || a.i - b.i;
		for (let n = 0; n < Math.max(x.length, y.length); n++) {
			const d = (x[n] ?? 0) - (y[n] ?? 0);
			if (d !== 0) return sign * d;
		}
		return a.i - b.i;
	});
	return placed.map((p) => p.row);
}

/** A probability as the table writes it: two decimals, in the interface's language (`0.93`,
 * `0,93`). */
export function probability(value: number, locale: string): string {
	return new Intl.NumberFormat(locale, {
		minimumFractionDigits: 2,
		maximumFractionDigits: 2
	}).format(value);
}

/** A scale's mean level, to one decimal (`2.4`). */
export function meanLevel(value: number, locale: string): string {
	return new Intl.NumberFormat(locale, {
		minimumFractionDigits: 1,
		maximumFractionDigits: 1
	}).format(value);
}

/** How many of the rows' files have a piece the provider refused or that failed. */
export function unreadPieces(row: SourceDecisions): { blocked: number; failed: number } {
	let blocked = 0;
	let failed = 0;
	for (const p of row.read.pieces) {
		if (p.standing === 'blocked') blocked++;
		else if (p.standing === 'failed') failed++;
	}
	return { blocked, failed };
}

/** Whether a file has more than one piece: a yes or no then names the page it is. */
export function severalPieces(row: SourceDecisions): boolean {
	return row.read.pieces.length > 1;
}

/** A piece of a file in words: `page 3`, `page 2 (left)`, `passage 4`, `whole file`. */
export function pieceName(piece: PieceRef, t: Messages['decisions']): string {
	switch (piece.kind) {
		case 'page':
			return piece.half ? t.pageHalf(piece.number, t.halves[piece.half]) : t.page(piece.number);
		case 'passage':
			return t.passage(piece.number);
		case 'chapter':
			return t.chapter(piece.number, piece.title ?? null);
		case 'segment':
			return t.passage(piece.index + 1);
		case 'turns':
			return t.passage(piece.number);
		case 'whole':
			return t.whole;
	}
}

/** An answer in words: the answer itself, then how sure, and a scale's mean level. */
export function saidWords(
	s: Said,
	t: Messages['decisions'],
	locale: string
): { answer: string; sure: string; more?: string } {
	switch (s.type) {
		case 'yes_no':
			return { answer: s.answer ? t.yes : t.no, sure: probability(s.sure, locale) };
		case 'choice':
			return { answer: s.option, sure: probability(s.probability, locale) };
		case 'scale':
			return {
				answer: s.description,
				sure: probability(s.probability, locale),
				more: t.meanLevel(meanLevel(s.mean, locale))
			};
	}
}

/** Every option's or level's probability, for a page's own answer. */
export function spread(
	s: Said,
	q: Question | undefined,
	t: Messages['decisions'],
	locale: string
): string {
	switch (s.type) {
		case 'yes_no':
			return `${t.yes} ${probability(s.yes, locale)} · ${t.no} ${probability(1 - s.yes, locale)}`;
		case 'choice':
			return s.options.map((o) => `${o.option} ${probability(o.probability, locale)}`).join(' · ');
		case 'scale': {
			const levels = q?.kind.type === 'scale' ? q.kind.levels : [];
			return s.levels.map((p, i) => `${levels[i] ?? i + 1} ${probability(p, locale)}`).join(' · ');
		}
	}
}
