// An analysis that quotes its text, read for the review: each entry of such a field as a card
// (a theme's name over its description, its quotations with who speaks and when, what the model
// wrote before the researcher corrected it), the answers set apart since no passage shows them,
// what an entry's fields read as while they are typed anew, and where a quotation stands in the
// text shown. Locating and checking quotations is the engine's: this only lays out what it kept.

import type { Anchor } from './bindings/Anchor.js';
import type { CitedEntry } from './bindings/CitedEntry.js';
import type { CitedEvidence } from './bindings/CitedEvidence.js';
import type { CitedValue } from './bindings/CitedValue.js';
import type { Field } from './bindings/Field.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { FieldValue } from './bindings/FieldValue.js';
import type { Unsupported } from './bindings/Unsupported.js';
import { messages, type Messages } from './i18n/index.js';
import { clock, pieceLabel } from './pieces.js';

/** A field's value when it is entries with their quotations. */
export function citedValue(value: FieldValue | undefined): CitedValue | null {
	return typeof value === 'object' && value !== null && !Array.isArray(value) ? value : null;
}

/** The cited value of field `key` among the answers; none when it holds none. */
export function citedOf(answers: FieldAnswer[], key: string): CitedValue | null {
	return citedValue(answers.find((a) => a.key === key)?.value);
}

/** An entry's own field as text: a list's items between semicolons, as the engine reads them
 * back when the field is typed anew. */
export function asText(value: FieldValue | undefined): string {
	if (typeof value === 'string') return value;
	if (Array.isArray(value))
		return value.filter((v): v is string => typeof v === 'string').join('; ');
	return '';
}

/** One entry's own field as a card shows it. */
export interface CardNote {
	key: string;
	label: string;
	value: string;
}

/** One entry as a card: its title (the first of two fields or more, a theme's name, or an
 * answer), its other fields, and its quotations in the order the engine kept them. An entry of
 * one field that says why a passage matters has no title: its quotations lead, and the field
 * follows them. */
export interface Card {
	title: string | null;
	notes: CardNote[];
	quotes: CitedEvidence[];
	/** Whether the notes come before the quotations (a theme's description) or after them. */
	notesFirst: boolean;
	/** True when the researcher created this entry themselves in the review. */
	added: boolean;
	/** The researcher read the quotations and says they support what the entry says. */
	confirmed: boolean;
	/** Words the model gave as the text's, which are not. */
	rejected: string[];
	/** What the model wrote in the fields the researcher corrected since. */
	theirs: CardNote[];
}

/** A cited field's own fields; none for another. */
export function ownFields(field: Field): Field[] {
	return field.kind.type === 'cited' ? field.kind.fields : [];
}

/** Whether an entry's first field is its title: a theme's name over its description, or an
 * answer over the passages that show it. */
const titled = (field: Field, own: Field[]): boolean =>
	own.length >= 2 || (field.kind.type === 'cited' && field.kind.answer === true);

/** An entry's own fields as text, in the fields' order, those left empty too. */
function notesOf(answers: FieldAnswer[], own: Field[]): CardNote[] {
	return own.map((f) => ({
		key: f.key,
		label: f.label,
		value: asText(answers.find((a) => a.key === f.key)?.value).trim()
	}));
}

/** One entry of `field` as its card; `model` is the same entry as the model gave it, if it did. */
export function cardOf(entry: CitedEntry, field: Field, model?: CitedEntry): Card {
	const own = ownFields(field);
	const notes = notesOf(entry.answers, own);
	const first = titled(field, own);
	const theirs = model ? notesOf(model.answers, own) : [];
	return {
		title: first ? notes[0]?.value || null : null,
		notes: (first ? notes.slice(1) : notes).filter((n) => n.value !== ''),
		quotes: entry.evidence,
		notesFirst: first,
		added: entry.added === true,
		confirmed: entry.confirmed === true,
		rejected: entry.rejected ?? [],
		theirs: theirs.filter((n, i) => n.value !== '' && n.value !== notes[i].value)
	};
}

/** The entries of `field` as cards, each with what the model wrote for it (`model`, its own
 * answers): the same entry by its number, which a correction never changes. */
export function cardsOf(
	value: CitedValue | null,
	field: Field,
	model: CitedValue | null = null
): Card[] {
	return (value?.entries ?? []).map((e) =>
		cardOf(e, field, e.id ? model?.entries.find((x) => x.id === e.id) : undefined)
	);
}

/** An answer of the model's set apart, since none of the words it gave for it is in the text. */
export interface LeftOut {
	title: string;
	notes: CardNote[];
	/** The words it gave; none when it gave none. */
	rejected: string[];
	/** The entry it becomes once put back, from 0: where the model had it. */
	place: number;
}

/** The answers of `field` set apart: what each says first, and the rest. */
export function leftOutOf(value: CitedValue | null, field: Field): LeftOut[] {
	return (value?.unsupported ?? []).map((u: Unsupported) => {
		const said = notesOf(u.answers, ownFields(field)).filter((n) => n.value !== '');
		return {
			title: said[0]?.value ?? '',
			notes: said.slice(1),
			rejected: u.rejected ?? [],
			place: (value?.entries ?? []).filter((e) => (e.id ?? 0) < u.id).length
		};
	});
}

/** How many of the model's quotations were not in the text, beyond those a card or an answer
 * left out shows: all of them in an answer kept before Kalamu kept their words. */
export function wordsNotShown(value: CitedValue | null): number {
	const shown = [...(value?.entries ?? []), ...(value?.unsupported ?? [])];
	const words = shown.reduce((n, entry) => n + (entry.rejected?.length ?? 0), 0);
	return Math.max((value?.left_out ?? 0) - words, 0);
}

/** Who said a quotation and when, as the card writes it: `Mariam · 00:04:12` or
 * `Claire, Mariam · turns 3–5 · 00:01:02`; for a passage of a document read from pages, its
 * page: `Page 3`; empty when none is known. */
export function saidBy(e: CitedEvidence, m: Messages = messages()): string {
	const speakers = e.speakers?.length
		? e.speakers.map((s) => s.trim()).filter(Boolean)
		: e.speaker?.trim()
			? [e.speaker.trim()]
			: [];
	// A document's paragraphs have numbers of Kalamu's own, which say nothing to a reader.
	const several = !e.page && e.end_turn !== undefined && e.end_turn > e.turn;
	const turns = several ? m.cited.turnsRange(e.turn, e.end_turn ?? e.turn) : null;
	return [
		speakers.length > 0 ? speakers.join(', ') : null,
		turns,
		e.start_ms === null ? null : clock(e.start_ms),
		e.page ? pieceLabel(e.page, m) : null
	]
		.filter((p): p is string => p !== null)
		.join(' · ');
}

/** The first words of a quotation, to name it on a button. */
export function quoteStart(quote: string, words = 6): string {
	const all = quote.trim().split(/\s+/);
	return all.length > words ? `${all.slice(0, words).join(' ')}…` : all.join(' ');
}

/** An entry's own fields as they are typed anew, by key. */
export function entryDraft(entry: CitedEntry, fields: Field[]): Record<string, string> {
	return Object.fromEntries(
		fields.map((f) => [f.key, asText(entry.answers.find((a) => a.key === f.key)?.value)])
	);
}

/** The fields typed differently from how they stood, in the fields' order. */
export function draftChanges(
	draft: Record<string, string>,
	before: Record<string, string>
): { key: string; value: string }[] {
	return Object.keys(before)
		.filter((key) => (draft[key] ?? '').trim() !== (before[key] ?? '').trim())
		.map((key) => ({ key, value: (draft[key] ?? '').trim() }));
}

/**
 * Where `chars` Unicode characters into `text` fall in JavaScript's UTF-16 units: the engine
 * counts a quotation's place in characters (an emoji or a letter beyond the first plane is one),
 * the browser in units (two for those).
 */
export function utf16At(text: string, chars: number): number {
	let at = 0;
	for (let n = 0; n < chars && at < text.length; n++) {
		const code = text.codePointAt(at) ?? 0;
		at += code > 0xffff ? 2 : 1;
	}
	return at;
}

/** How many Unicode characters the first `units` UTF-16 units of `text` hold: a place the
 * browser gives, as the engine counts it. */
export function charsAt(text: string, units: number): number {
	return Array.from(text.slice(0, units)).length;
}

/** A quotation's place in `text`, in UTF-16 units, from its anchor in characters. */
export function utf16Span(text: string, anchor: Anchor): { start: number; end: number } {
	const start = utf16At(text, anchor.start);
	return { start, end: start + utf16At(text.slice(start), anchor.end - anchor.start) };
}
