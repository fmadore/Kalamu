// Changes to an answer that quotes its text in the browser preview, as the engine makes them
// (`core::analysis::cited::edit`), for the samples that have one: the interview and the article
// of a literature review. Development builds only.

import type { CitedEdit } from '../bindings/CitedEdit.js';
import type { CitedEntry } from '../bindings/CitedEntry.js';
import type { CitedEvidence } from '../bindings/CitedEvidence.js';
import type { CitedValue } from '../bindings/CitedValue.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { Turn } from '../bindings/Turn.js';

/** The text the sample analysis read, with its turns and, for a document, each one's page. */
export interface QuotedText {
	text: string;
	turns: Turn[];
	pages?: number[];
}

/** Characters, as the engine counts them (an emoji is one). */
export const chars = (s: string) => Array.from(s).length;

/** The words of turn `n` (from 1), as its quotation: placed as the engine places it. */
export function quoteOf(source: QuotedText, n: number, words: string): CitedEvidence {
	const turn = source.turns[n - 1];
	const said = Array.from(source.text).slice(turn.start, turn.end).join('');
	const at = said.indexOf(words);
	if (at < 0) throw new Error(`not in turn ${n}: ${words}`);
	const start = turn.start + chars(said.slice(0, at));
	return evidence(source, n, start, start + chars(words));
}

function evidence(source: QuotedText, n: number, start: number, end: number): CitedEvidence {
	const turn = source.turns[n - 1];
	const page = source.pages?.[n - 1];
	return {
		anchor: { part: page === undefined ? 0 : page - 1, start, end },
		quote: Array.from(source.text).slice(start, end).join(''),
		turn: n,
		speaker: turn.speaker,
		start_ms: turn.start_ms,
		end_ms: turn.end_ms,
		...(page === undefined ? {} : { page: { kind: 'page' as const, number: page } })
	};
}

/** A passage of the text, in characters, as the researcher's quotation, as
 * `core::analysis::cited::evidence_at` finds it: its spaces at either end left out, within one
 * turn. */
function addedAt(source: QuotedText, start: number, end: number): CitedEvidence | null {
	const chosen = Array.from(source.text).slice(start, end).join('');
	const from = start + (chosen.length - chosen.trimStart().length);
	const to = end - (chosen.length - chosen.trimEnd().length);
	const n = source.turns.findIndex((t) => t.start <= from && to <= t.end);
	if (to <= from || n < 0) return null;
	return { ...evidence(source, n + 1, from, to), added: true };
}

function valueOf(answers: FieldAnswer[], key: string): CitedValue {
	const value = answers.find((a) => a.key === key)?.value;
	if (typeof value !== 'object' || value === null || Array.isArray(value))
		throw { id: 'cited.not_cited', detail: key };
	return value;
}

/** One change to a cited field; `source` for one that takes a passage of the text. */
export function editCited(
	answers: FieldAnswer[],
	key: string,
	change: CitedEdit,
	source?: QuotedText
): FieldAnswer[] {
	const out: FieldAnswer[] = structuredClone(answers);
	const value = valueOf(out, key);
	const passage = (start: number, end: number) => {
		const added = source ? addedAt(source, start, end) : null;
		if (!added) throw { id: 'cited.not_in_turn' };
		return added;
	};
	if (change.kind === 'add_entry') {
		const { start, end } = change;
		value.numbered = (value.numbered ?? 0) + 1;
		value.entries.push({
			id: value.numbered,
			answers: Object.entries(change.answers).map(([k, v]) => ({ key: k, value: v })),
			evidence: start === undefined || end === undefined ? [] : [passage(start, end)],
			added: true
		});
		return out;
	}
	if (change.kind === 'put_back') {
		const back = value.unsupported?.splice(change.left_out, 1)[0];
		if (!back) throw { id: 'cited.no_entry', detail: String(change.left_out) };
		value.dropped = Math.max(value.dropped - 1, 0);
		const place = value.entries.filter((e) => (e.id ?? 0) < back.id).length;
		value.entries.splice(place, 0, { ...back, evidence: [] });
		return out;
	}
	const entry = value.entries[change.entry];
	if (!entry) throw { id: 'cited.no_entry', detail: String(change.entry) };
	if (change.kind === 'remove_entry') value.entries.splice(change.entry, 1);
	else editEntry(entry, change, passage);
	return out;
}

/** One change to an entry: any but the confirmation itself takes the confirmation back. */
function editEntry(
	entry: CitedEntry,
	change: Exclude<CitedEdit, { kind: 'add_entry' | 'put_back' | 'remove_entry' }>,
	passage: (start: number, end: number) => CitedEvidence
): void {
	const { evidence } = entry;
	if (change.kind === 'confirm') {
		if (evidence.length === 0) throw { id: 'cited.nothing_to_confirm' };
		entry.confirmed = change.confirmed;
		return;
	}
	if (change.kind === 'add_quotation') {
		const added = passage(change.start, change.end);
		const same = (e: CitedEvidence) =>
			e.anchor.start === added.anchor.start && e.anchor.end === added.anchor.end;
		if (evidence.some(same)) return;
		evidence.push(added);
	} else if (change.kind === 'remove_quotation') {
		if (!evidence[change.quotation])
			throw { id: 'cited.no_quotation', detail: String(change.quotation) };
		evidence.splice(change.quotation, 1);
	} else {
		const kept = entry.answers.find((a) => a.key === change.key);
		if (kept) kept.value = change.value;
		else entry.answers.push({ key: change.key, value: change.value });
	}
	entry.confirmed = false;
}
