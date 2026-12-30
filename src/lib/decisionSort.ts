// *Sort and decide* on a quick decision's job page: where each file falls is Rust's rule
// (`decision_sort`, `engine::decisions::sort_files`), which `kalamu-cli decide` applies too. This
// only holds the controls (the questions sorted by, their answers and their ranges) and writes
// the numbers in the interface's language.

import type { Group } from './bindings/Group.js';
import type { Question } from './bindings/Question.js';
import type { SortAsked } from './bindings/SortAsked.js';
import type { SortedBy } from './bindings/SortedBy.js';
import type { SortedFile } from './bindings/SortedFile.js';
import type { Together } from './bindings/Together.js';
import { meanLevel, probability } from './decisionTable.js';
import type { Messages } from './i18n/index.js';

/** The two answers of a yes or no, as `core::decision` names them. */
export const YES = 'yes';
export const NO = 'no';

/** A question the files are sorted by, as its controls hold it. */
export interface SortQuestion {
	/** What tells it from the others on the page while some come and go. */
	id: number;
	key: string;
	/** The answer measured: a choice's option, the yes or the no of a yes or no; none for a scale. */
	answer: string | null;
	/** Set aside below this, kept at or above `upper`. */
	lower: number;
	upper: number;
}

/** The answers a question can be sorted by; none for a scale, sorted by its mean level. */
export function answersOf(question: Question): string[] {
	if (question.kind.type === 'choice') return question.kind.options.map((o) => o.id);
	return question.kind.type === 'yes_no' ? [YES, NO] : [];
}

/** The answer a question newly chosen is measured by beside the `others`: a choice's first option
 * none of them measures, the yes of a yes or no, none for a scale; `undefined` when nothing of the
 * question is left to sort by. */
export function freeAnswer(question: Question, others: SortQuestion[]): string | null | undefined {
	const same = others.filter((o) => o.key === question.key);
	if (question.kind.type === 'choice') {
		return answersOf(question).find((a) => !same.some((o) => o.answer === a));
	}
	if (same.length > 0) return undefined;
	return question.kind.type === 'yes_no' ? YES : null;
}

/** `question` as a sort starts by it: from its own thresholds, measured by the answer `wanted` when
 * it has it and none of the `others` measures it, else by a free one. */
export function startQuestion(
	question: Question,
	others: SortQuestion[],
	id: number,
	wanted: string | null = null
): SortQuestion | undefined {
	const taken = others.some((o) => o.key === question.key && o.answer === wanted);
	const answer =
		wanted !== null && !taken && answersOf(question).includes(wanted)
			? wanted
			: freeAnswer(question, others);
	if (answer === undefined) return undefined;
	return { id, key: question.key, answer, ...startingThresholds(question) };
}

/** The question to sort by beside those `held`: the first not sorted by yet, else a choice with an
 * option left. */
export function nextQuestion(questions: Question[], held: SortQuestion[]): Question | undefined {
	const free = questions.filter((q) => freeAnswer(q, held) !== undefined);
	return free.find((q) => !held.some((h) => h.key === q.key)) ?? free[0];
}

/** The questions `held` as another model was asked them, each from its own thresholds again, since a
 * threshold set on one model does not carry to another; the first question when it was asked none
 * of them. */
export function startedAgain(questions: Question[], held: SortQuestion[]): SortQuestion[] {
	const again: SortQuestion[] = [];
	const start = (question: Question | undefined, id: number, answer: string | null) => {
		const started = question && startQuestion(question, again, id, answer);
		if (started) again.push(started);
	};
	for (const h of held) {
		start(
			questions.find((q) => q.key === h.key),
			h.id,
			h.answer
		);
	}
	if (again.length === 0) start(questions[0], 0, null);
	return again;
}

/** What Rust is asked to sort by. */
export function sortAsked(held: SortQuestion[], together: Together): SortAsked {
	return {
		criteria: held.map((h) => ({
			question: h.key,
			...(h.answer === null ? {} : { option: h.answer }),
			keep_at: h.upper,
			set_aside_below: h.lower
		})),
		together
	};
}

/** The thresholds a question's slider moves between, as `engine::decisions::threshold_range`
 * checks them: a probability from 0 to 1, or a scale's mean level from 1 to its number of
 * levels. */
export function thresholdRange(question: Question): { min: number; max: number; step: number } {
	if (question.kind.type === 'scale') {
		return { min: 1, max: Math.max(1, question.kind.levels.length), step: 0.1 };
	}
	return { min: 0, max: 1, step: 0.01 };
}

/** The thresholds a question starts with: a third of the way up and two thirds, rounded to the
 * slider's step. */
export function startingThresholds(question: Question): { lower: number; upper: number } {
	const { min, max, step } = thresholdRange(question);
	const at = (share: number) => roundTo(min + (max - min) * share, step);
	return { lower: at(0.3), upper: at(0.7) };
}

/** `value` on the step's grid, without the binary fractions' tails (`0.30000000000000004`). */
export function roundTo(value: number, step: number): number {
	const places = step >= 1 ? 0 : Math.round(-Math.log10(step));
	return Number((Math.round(value / step) * step).toFixed(places));
}

/** A threshold moved to `value`, kept in the range and on the step; the lower one never above
 * the upper one, nor the upper below the lower. */
export function moved(
	value: number,
	range: { min: number; max: number; step: number },
	limit: { atMost?: number; atLeast?: number } = {}
): number {
	let v = Number.isFinite(value) ? value : range.min;
	v = Math.min(range.max, Math.max(range.min, v));
	if (limit.atMost !== undefined) v = Math.min(v, limit.atMost);
	if (limit.atLeast !== undefined) v = Math.max(v, limit.atLeast);
	return roundTo(v, range.step);
}

/** A threshold as its field and its slider's value text write it. */
export function thresholdText(value: number, question: Question, locale: string): string {
	return question.kind.type === 'scale' ? meanLevel(value, locale) : probability(value, locale);
}

/** What a file's number measures, in words: `Yes: 0.93`, `letter: 0.81`, `Mean level 2.4`. */
export function valueText(
	value: number | null,
	by: Pick<SortedBy, 'question' | 'option'>,
	m: Messages
): string {
	const t = m.decisions;
	if (value === null) return t.valueNone;
	const tag = m.locale.tag;
	switch (by.question.kind.type) {
		case 'yes_no':
			return by.option === NO
				? t.valueNo(probability(value, tag))
				: t.valueYes(probability(value, tag));
		case 'choice':
			return t.valueOption(by.option ?? '', probability(value, tag));
		case 'scale':
			return t.valueLevel(meanLevel(value, tag));
	}
}

/** Which files a filter shows. */
export type Shown = 'all' | Group;

/** The places, among the sort's files, of those `shown` shows: every file, or one group's. */
export function shownPlaces(files: SortedFile[], shown: Shown): number[] {
	const places: number[] = [];
	files.forEach((f, i) => {
		if (shown === 'all' || f.group === shown) places.push(i);
	});
	return places;
}

/** A count in the interface's language, its thousands grouped (`3,104`, `3 104`). */
export function count(n: number, locale: string): string {
	return new Intl.NumberFormat(locale).format(n);
}

/** The first line of a text, for a text file's card: its first line with words on it, cut to
 * about a line. */
export function firstLine(text: string, most = 140): string {
	const line =
		text
			.split(/\r?\n/)
			.map((l) => l.trim())
			.find((l) => l.length > 0) ?? '';
	return line.length > most ? `${line.slice(0, most - 1).trimEnd()}…` : line;
}
