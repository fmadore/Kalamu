// A project's comparison table as the interface shows it (#675): its analyses and their columns
// in the interface's words, what a cell shows before it is opened, the answers a filter can ask
// for, and what is said of a reading. Which documents are compared, what became of each and
// which reading stands are Rust's (`kalamu_projects::matrix`). Pure, so it is tested without
// the app.

import type { Anchor } from './bindings/Anchor.js';
import type { Catalog } from './bindings/Catalog.js';
import type { CitedEvidence } from './bindings/CitedEvidence.js';
import type { Field } from './bindings/Field.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { MatrixAnalysis } from './bindings/MatrixAnalysis.js';
import type { MatrixAnswer } from './bindings/MatrixAnswer.js';
import type { MatrixCell } from './bindings/MatrixCell.js';
import type { MatrixColumn } from './bindings/MatrixColumn.js';
import type { MatrixKind } from './bindings/MatrixKind.js';
import type { MatrixReading } from './bindings/MatrixReading.js';
import type { MatrixRow } from './bindings/MatrixRow.js';
import type { MatrixSource } from './bindings/MatrixSource.js';
import type { MatrixState } from './bindings/MatrixState.js';
import { modelNameOf } from './catalogText.js';
import { asText, cardOf, citedValue, ownFields, quoteStart } from './cited.js';
import {
	choiceLabel,
	formatDate,
	listNames,
	localiseFields,
	presetName,
	type Messages
} from './i18n/index.js';

/** A column with its field in the interface's words. */
export interface Column {
	column: MatrixColumn;
	field: Field;
}

/** An analysis as the table names it, with its columns, hidden ones too. */
export interface Compared {
	analysis: MatrixAnalysis;
	/** The question it was asked, for one that asks the researcher's; else its prompt's name. */
	name: string;
	columns: Column[];
}

/** The analyses in the interface's words, in the order given. */
export function comparedOf(analyses: MatrixAnalysis[], m: Messages): Compared[] {
	return analyses.map((analysis) => {
		const asked = { fields: analysis.columns.map((c) => c.field) };
		const { fields } = localiseFields(analysis.preset_id, asked);
		return {
			analysis,
			name: analysis.question
				? m.common.quoted(analysis.question)
				: presetName(analysis.preset_id, analysis.name),
			columns: analysis.columns.map((column, i) => ({ column, field: fields[i] }))
		};
	});
}

/** The columns shown of an analysis: a row's cells are theirs, in this order. */
export function shownColumns(of: Compared): Column[] {
	return of.columns.filter((c) => c.column.shown);
}

/** An entry in a cell: what it says first, its choices as marks, and how many passages show
 * it; no number for one that quotes nothing by nature. */
export interface Entry {
	title: string;
	marks: string[];
	passages: number | null;
}

/** What a cell shows before it is opened. An answer that is there says what it is; one that is
 * not says which of the two it is, so that nothing absent reads as a finding. */
export type Shown =
	| { kind: 'not_asked' }
	| { kind: 'no_answer' }
	| { kind: 'text'; text: string }
	| { kind: 'items'; items: string[] }
	| { kind: 'entries'; entries: Entry[]; apart: number };

/** The choices an entry's own fields answered, in the interface's words. */
function marksIn(answers: FieldAnswer[], own: Field[]): string[] {
	return own.flatMap((f) => {
		if (f.kind.type !== 'choice' && f.kind.type !== 'choices') return [];
		const said = answers.find((a) => a.key === f.key)?.value;
		const values = Array.isArray(said) ? said : [said];
		return values
			.filter((v): v is string => typeof v === 'string' && v !== '')
			.map((v) => choiceLabel(f, v));
	});
}

export function shownOf(cell: MatrixCell, field: Field): Shown {
	if (cell.kind !== 'answer') return { kind: cell.kind };
	const { value } = cell.answer;
	const cited = citedValue(value);
	if (cited) {
		const own = ownFields(field);
		return {
			kind: 'entries',
			entries: cited.entries.map((entry) => {
				const card = cardOf(entry, field);
				const words = own.filter((f) => f.kind.type === 'text' || f.kind.type === 'list');
				const said = words.map((f) => asText(entry.answers.find((a) => a.key === f.key)?.value));
				const quote = card.quotes[0]?.quote;
				return {
					// One whose passages are what was asked for shows the first of them.
					title: card.title ?? (quote ? quoteStart(quote, 24) : (said.find(Boolean) ?? '')),
					marks: marksIn(entry.answers, own),
					passages: card.quotes.length
				};
			}),
			// `dropped` counts them all, `unsupported` those whose words were kept.
			apart: Math.max(cited.unsupported?.length ?? 0, cited.dropped)
		};
	}
	if (field.kind.type === 'entries' && Array.isArray(value)) {
		const own = field.kind.fields;
		return {
			kind: 'entries',
			entries: value.flatMap((row) => {
				if (typeof row === 'string') return [];
				const said = row.filter((a) => own.find((f) => f.key === a.key)?.kind.type !== 'choice');
				return [
					{
						title: said.map((a) => asText(a.value)).find(Boolean) ?? '',
						marks: marksIn(row, own),
						passages: null
					}
				];
			}),
			apart: 0
		};
	}
	if (Array.isArray(value)) {
		const items = value.filter((v): v is string => typeof v === 'string');
		return { kind: 'items', items: items.map((v) => choiceLabel(field, v)) };
	}
	const text = typeof value === 'string' ? value : '';
	return { kind: 'text', text: choiceLabel(field, text) };
}

/** Who wrote a document and when, as it is cited: "Diallo and Koné 2021". */
export function whoWords(row: Pick<MatrixRow, 'authors' | 'year'>): string {
	const { authors } = row;
	const names = authors.length > 3 ? `${authors[0]} et al.` : listNames(authors);
	return [names, row.year].filter(Boolean).join(' ');
}

/** Numbers of pages or parts, those that follow each other as a range: "3–9, 12". */
export function numbersList(numbers: number[]): string {
	const runs: [number, number][] = [];
	for (const n of numbers.toSorted((a, b) => a - b)) {
		const last = runs.at(-1);
		if (last && n <= last[1] + 1) last[1] = Math.max(n, last[1]);
		else runs.push([n, n]);
	}
	return runs.map(([a, b]) => (a === b ? `${a}` : `${a}–${b}`)).join(', ');
}

/** What a state asks of the researcher, which its colour says beside its words. */
export type Tone = 'ok' | 'warn' | 'danger' | null;
export const TONE: Record<MatrixState, Tone> = {
	read: null,
	to_choose: 'warn',
	waiting: null,
	failed: 'danger',
	not_read: null,
	incomplete: 'warn',
	changed: 'warn',
	earlier_version: null,
	to_review: null,
	reviewed: 'ok'
};

/** Every state, in the order they are listed: what became of a document, then what is said of
 * those read. */
export const STATES = Object.keys(TONE) as MatrixState[];

/** What is said of a reading beside its answers, in words: every state but the one its answers
 * say by being there, and which pages or parts are missing rather than that some are. */
export function marksOf(
	reading: MatrixReading,
	m: Messages
): { state: MatrixState; words: string; tone: Tone }[] {
	const t = m.matrix;
	return reading.states
		.filter((s) => s !== 'read')
		.map((state) => {
			const lacks =
				state === 'incomplete'
					? [
							reading.missing.length > 0 &&
								t.missing(reading.missing.length, numbersList(reading.missing)),
							reading.parts_failed.length > 0 &&
								t.partsFailed(reading.parts_failed.length, numbersList(reading.parts_failed))
						].filter((w): w is string => typeof w === 'string')
					: [];
			return { state, words: lacks.join(', ') || t.states[state], tone: TONE[state] };
		});
}

/** A model by its name, or its id for one the list no longer names. */
export function modelWords(
	of: Pick<MatrixSource, 'provider' | 'model'>,
	catalog: Catalog | null
): string {
	return catalog ? modelNameOf(catalog, of.provider, of.model) : of.model;
}

/** The version of the prompt a reading was made with, where the analysis had several; empty for
 * an analysis that never changed. `sentence` says it as one of its own. */
export function promptWords(
	analysis: MatrixAnalysis,
	version: string,
	m: Messages,
	sentence = false
): string {
	const at = analysis.versions.findIndex((v) => v.fingerprint === version);
	if (analysis.versions.length < 2 || at < 0) return '';
	if (at === 0) return sentence ? '' : m.matrix.newestPrompt;
	const day = formatDate(analysis.versions[at].first_asked);
	return sentence ? m.matrix.askedBefore(day) : m.matrix.promptOf(day);
}

/** A way an analysis read documents, told from the others: its model, and the version of the
 * prompt where there were several. */
export function kindWords(
	analysis: MatrixAnalysis,
	kind: MatrixKind,
	catalog: Catalog | null,
	m: Messages
): string {
	const prompt = promptWords(analysis, kind.version, m);
	return m.matrix.kind(modelWords(kind, catalog), prompt, kind.documents);
}

/** An answer a filter can ask for, by a value a list can hold. */
export interface AnswerOption {
	key: string;
	label: string;
}

export const answerKey = (answer: MatrixAnswer): string =>
	JSON.stringify([answer.of, answer.value ?? null]);

/** The answer a list's value asks for. */
export function answerOf(key: string): MatrixAnswer {
	const [of, value] = JSON.parse(key) as [string, string | null];
	return value === null ? { of } : { of, value };
}

/** Whether an answer asked for is one of this column, or of a field of its entries. */
export const isOf = (of: string, column: string): boolean =>
	of === column || of.startsWith(`${column}.`);

/** A column's field, or the one of its entries' fields that `of` names. */
function fieldOf(of: string, column: Column): Field | null {
	if (of === column.column.id) return column.field;
	const { kind } = column.field;
	if (kind.type !== 'cited' && kind.type !== 'entries') return null;
	return kind.fields.find((f) => of === `${column.column.id}.${f.key}`) ?? null;
}

/** A field's name in a list: its own, under its column's for one of its entries' fields, and
 * under its analysis's where several are shown. */
function fieldWords(of: string, column: Column, analysis: string | null, m: Messages): string {
	const field = fieldOf(of, column) ?? column.field;
	const { label } = column.field;
	const own = field === column.field ? label : m.matrix.answersOf(label, field.label);
	return analysis ? m.matrix.answersOf(analysis, own) : own;
}

/** The answers the documents selected gave, by field, each with how many gave it, then the
 * columns some of those read have no answer in. */
export function answerGroups(
	compared: Compared[],
	m: Messages
): { label: string; options: AnswerOption[] }[] {
	const groups: { label: string; options: AnswerOption[] }[] = [];
	const without: AnswerOption[] = [];
	for (const of of compared) {
		const named = compared.length > 1 ? of.name : null;
		for (const column of shownColumns(of)) {
			const { id, values, answered } = column.column;
			const fields = new Map<string, AnswerOption[]>();
			for (const v of values.filter((v) => v.documents > 0)) {
				const field = fieldOf(v.of, column);
				if (!field) continue;
				const options = fields.get(v.of) ?? [];
				options.push({
					key: answerKey({ of: v.of, value: v.value }),
					label: m.matrix.counted(choiceLabel(field, v.value), v.documents)
				});
				fields.set(v.of, options);
			}
			for (const [field, options] of fields) {
				groups.push({ label: fieldWords(field, column, named, m), options });
			}
			if (answered < of.analysis.counts.read) {
				without.push({ key: answerKey({ of: id }), label: fieldWords(id, column, named, m) });
			}
		}
	}
	return without.length > 0
		? [...groups, { label: m.matrix.withoutAnswer, options: without }]
		: groups;
}

/** An answer asked for, on the button that stops asking for it. */
export function askedWords(answer: MatrixAnswer, compared: Compared[], m: Messages): string {
	for (const of of compared) {
		const column = of.columns.find((c) => isOf(answer.of, c.column.id));
		if (!column) continue;
		const field = fieldOf(answer.of, column) ?? column.field;
		return answer.value === undefined
			? m.matrix.noAnswerIn(field.label)
			: m.matrix.answerIs(field.label, choiceLabel(field, answer.value));
	}
	return answer.value ?? '';
}

/** Whether two of the answers asked for are of one column's entries, and so of one entry. */
export function inOneEntry(answers: MatrixAnswer[], compared: Compared[]): boolean {
	return compared.some((of) =>
		of.columns.some(
			(c) => answers.filter((a) => a.of.startsWith(`${c.column.id}.`) && a.value).length > 1
		)
	);
}

/** Whether the text no longer holds a passage as the analysis read it. */
export function changedAt(e: CitedEvidence, changed: Anchor[]): boolean {
	const { part, start, end } = e.anchor;
	return changed.some((a) => a.part === part && a.start === start && a.end === end);
}

/** Whether any column shown quotes its text: there are then passages to export. */
export function quotesText(compared: Compared[]): boolean {
	return compared.some((of) => shownColumns(of).some((c) => c.field.kind.type === 'cited'));
}
