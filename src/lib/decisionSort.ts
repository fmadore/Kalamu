// *Sort and decide* on a quick decision's job page: where each file falls is Rust's rule
// (`decision_sort`, `engine::decisions::sort_files`), which `kalamu-cli decide` applies too. This
// only holds the controls' ranges and writes the numbers in the interface's language.

import type { Group } from './bindings/Group.js';
import type { Question } from './bindings/Question.js';
import type { SortedFile } from './bindings/SortedFile.js';
import { meanLevel, probability } from './decisionTable.js';
import type { Messages } from './i18n/index.js';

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
	file: SortedFile,
	question: Question,
	option: string | null,
	m: Messages
): string {
	const t = m.decisions;
	const value = file.placed.value;
	if (value === null || value === undefined) return t.valueNone;
	const tag = m.locale.tag;
	switch (question.kind.type) {
		case 'yes_no':
			return t.valueYes(probability(value, tag));
		case 'choice':
			return t.valueOption(option ?? '', probability(value, tag));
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
		if (shown === 'all' || f.placed.group === shown) places.push(i);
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
