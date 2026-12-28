// The works two publications cite (#664), for the pretend back end: an article whose list of
// references is on pages 22 to 25, one of them cut by a page break, one with a dash for its
// authors, two read as one, a running head taken for one and a last page that could not be read;
// and a thesis chapter kept as text. What was read of them is what Rust makes of the ready-made
// prompt's rows (`bibliography.json`, written by `cargo test`); a change is made here roughly as
// `core::bibliography::edit` makes it. `?bibliography` lists the job; `?publications` has *Add
// files* give three publications to look for the bibliography of. Development builds only.

import type { CitedReference } from '../bindings/CitedReference.js';
import type { Correction } from '../bindings/Correction.js';
import type { DocumentReferences } from '../bindings/DocumentReferences.js';
import type { Doubt } from '../bindings/Doubt.js';
import type { Field } from '../bindings/Field.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { FieldValue } from '../bindings/FieldValue.js';
import type { InspectedFile } from '../bindings/InspectedFile.js';
import type { Job } from '../bindings/Job.js';
import type { JobReferences } from '../bindings/JobReferences.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PageRange } from '../bindings/PageRange.js';
import type { PieceRef } from '../bindings/PieceRef.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { PrintedAt } from '../bindings/PrintedAt.js';
import type { ReferenceAt } from '../bindings/ReferenceAt.js';
import type { ReferenceCounts } from '../bindings/ReferenceCounts.js';
import type { ReferenceEdit } from '../bindings/ReferenceEdit.js';
import type { ReferencePart } from '../bindings/ReferencePart.js';
import type { ReferencesWritten } from '../bindings/ReferencesWritten.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import shippedFields from '../i18n/defaultFields.json';
import shippedNames from '../i18n/defaultNames.json';
import sample from './bibliography.json';
import { progressOf } from './mockLarge.js';
import { recordsJob, recordsSource } from './mockRecords.js';
import { say } from './mockNames.js';

declare global {
	interface Window {
		/** What the job's references were last asked to be written as. */
		__kalamuReferencesWritten?: { format: string; path: string };
	}
}

const params = typeof location === 'undefined' ? null : new URLSearchParams(location.search);
const flag = (name: string) => params?.has(name) ?? false;

const PRESET = 'analysis.references';
const fields = (shippedFields as Record<string, Field[]>)[PRESET];
const group = fields[0];
const columns = group.kind.type === 'entries' ? group.kind.fields : [];
const printed = columns.find((c) => c.part === 'printed')!;

/** A document's references as they were read, a column left empty written with the others. */
function whole(document: DocumentReferences): DocumentReferences {
	const references = document.references.map((r) => ({ ...r, cells: allCells(r) }));
	return { ...document, references };
}

const emptyOf = (column: Field): FieldValue => (column.kind.type === 'list' ? [] : '');

function allCells(reference: Pick<CitedReference, 'cells'>): CitedReference['cells'] {
	return columns
		.filter((c) => c !== printed)
		.map(
			(c) =>
				reference.cells.find((cell) => cell.key === c.key) ?? {
					key: c.key,
					...(c.part ? { part: c.part } : {}),
					value: emptyOf(c),
					typed: false
				}
		);
}

const read = (sample.documents as unknown as DocumentReferences[]).map(whole);
/** As the researcher leaves them, by their source's id. */
const left = new Map(read.map((d) => [d.source.id, structuredClone(d)]));

export const [articleSource, chapterSource] = read.map((d) => d.source);

const SETUP = '00000000-0000-0000-0000-0000000000b1';
export const BIBLIOGRAPHY_JOB = '00000000-0000-0000-0000-0000000000jb';

export const bibliographyJob: Job = {
	...recordsJob,
	id: BIBLIOGRAPHY_JOB,
	name: say('Works cited, two publications', 'Travaux cités, deux publications'),
	sources: [articleSource, chapterSource],
	setups: [
		{
			...recordsJob.setups[0],
			id: SETUP,
			prompt: {
				...recordsJob.setups[0].prompt,
				preset_id: PRESET,
				preset_name: (shippedNames as Record<string, string>)[PRESET],
				schema: { fields }
			}
		}
	],
	output: { ...recordsJob.output, formats: ['bibtex', 'xlsx'] }
};

/** Listed among the jobs only where the preview is of it, so the other screens' lists stay as
 * they are. */
export function bibliographyListed(like: JobSummary | undefined): JobSummary[] {
	const opened = flag('bibliography') || /references/.test(params?.get('view') ?? '');
	if (!opened || !like) return [];
	return [
		{
			...like,
			id: BIBLIOGRAPHY_JOB,
			name: bibliographyJob.name,
			task: 'analysis',
			references: true,
			status: 'completed_with_errors',
			source_count: 2,
			setup_count: 1,
			pieces_total: 5,
			pieces_finished: 4,
			pieces_failed: 1,
			pieces_truncated: 0,
			workflow: null
		}
	];
}

// What the publications print where they are read.

const CHAPTER = [
	'Les registres des mosquées ne sont pas de simples listes : ils disent qui compte, et pour qui. C’est ce que montre le dépouillement des trois comités étudiés dans ce chapitre.',
	'Bibliographie'
];
const chapterText = [
	...CHAPTER,
	...read[1].references.map((r) => r.rows.map((row) => row.printed).join(' '))
].join('\n\n');

/** What the page that could not be read prints, which nothing in Kalamu knows. */
const UNREAD = [
	'113–131.',
	'Sylla, O. (2015). Dix ans de mosquées à Pikine : un recensement. Dakar.'
];

/** The lines of a page of the article, one per reference on it. */
function linesOn(index: number): string[] {
	const rows = read[0].references.flatMap((r) => r.rows.filter((row) => row.index === index));
	return rows.length > 0 ? rows.map((row) => row.printed) : UNREAD;
}

const escaped = (text: string) =>
	text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

/** Words put on lines of about `most` letters. */
function wrapped(text: string, most: number): string[] {
	const lines = [''];
	for (const word of text.split(' ')) {
		const last = lines[lines.length - 1];
		if (last && last.length + word.length + 1 > most) lines.push(word);
		else lines[lines.length - 1] = last ? `${last} ${word}` : word;
	}
	return lines;
}

/** A page of the article's list of references, drawn: its running head, its heading on the
 * first, and each reference with its first line hanging. */
function drawnPage(index: number): string {
	const number = 22 + index;
	const out: string[] = [];
	let y = 118;
	const line = (x: number, text: string, more = '') => {
		out.push(`<text x="${x}" y="${y}"${more}>${escaped(text)}</text>`);
		y += 21;
	};
	if (index === 0) {
		line(80, 'References', ' font-size="19" font-weight="600"');
		y += 14;
	}
	for (const text of linesOn(index)) {
		if (text.startsWith('COUNTING')) continue;
		wrapped(text, 66).forEach((words, i) => line(i === 0 ? 80 : 104, words));
		y += 9;
	}
	return (
		`<svg xmlns="http://www.w3.org/2000/svg" width="1240" height="1754" viewBox="0 0 620 877" font-family="Georgia, 'Liberation Serif', serif" font-size="14.5" fill="#26221d">` +
		`<rect width="620" height="877" fill="#fbf8f1"/>` +
		`<text x="80" y="72" font-size="11" letter-spacing="1">COUNTING THE FAITHFUL</text>` +
		`<text x="540" y="72" font-size="11" text-anchor="end">${number}</text>` +
		`${out.join('')}</svg>`
	);
}

/** A page as the app sends one: its media type counted and named, then its bytes. */
function pageBytes(index: number): ArrayBuffer {
	const bytes = new TextEncoder();
	const mime = bytes.encode('image/svg+xml');
	const drawn = bytes.encode(drawnPage(index));
	const answer = new Uint8Array(1 + mime.length + drawn.length);
	answer[0] = mime.length;
	answer.set(mime, 1);
	answer.set(drawn, 1 + mime.length);
	return answer.buffer;
}

function base64(text: string): string {
	return btoa(Array.from(new TextEncoder().encode(text), (b) => String.fromCharCode(b)).join(''));
}

// The pages as pieces, which say whether each is reviewed and whether it was changed.

interface PageMark {
	reviewed: boolean;
	/** Its rows as the researcher left them, with the document's references as they then were. */
	fields: FieldAnswer[] | null;
}
const marks = new Map<string, PageMark>();
const markOf = (sourceId: string, index: number) =>
	marks.get(`${sourceId}/${index}`) ?? { reviewed: false, fields: null };

function piecesOf(document: DocumentReferences): { index: number; piece: PieceRef }[] {
	const pages = new Map<number, PieceRef>();
	for (const row of document.references.flatMap((r) => r.rows)) pages.set(row.index, row.piece);
	for (const page of document.unread ?? []) pages.set(page.index, page.piece);
	return [...pages].map(([index, piece]) => ({ index, piece })).sort((a, b) => a.index - b.index);
}

/** A page's rows as the model answers them. */
function answersOf(document: DocumentReferences, index: number): FieldAnswer[] {
	const rows = document.references.flatMap((r) =>
		r.rows
			.filter((row) => row.index === index)
			.map((row) => [{ key: printed.key, value: row.printed }, ...r.cells])
	);
	return [{ key: group.key, value: rows as unknown as FieldValue }];
}

function pieceViews(document: DocumentReferences): PieceView[] {
	const unread = new Set((document.unread ?? []).map((p) => p.index));
	return piecesOf(document).map(({ index, piece }) => {
		const failed = unread.has(index);
		const mark = markOf(document.source.id, index);
		return {
			setup_id: SETUP,
			source_id: document.source.id,
			index,
			piece,
			status: failed ? 'failed' : 'done',
			error: failed ? 'The provider could not be reached: overloaded' : null,
			...(failed ? { reason: { id: 'provider.transient', detail: 'overloaded' } } : {}),
			ai_text: '',
			corrected_text: null,
			reviewed: mark.reviewed,
			model_version: 'gemini-3.8-flash-001',
			cost_usd: failed ? null : 0.004,
			segments: [],
			ai_fields: failed ? [] : answersOf(document, index),
			corrected_fields: mark.fields,
			speakers: [],
			speaker_names: {},
			source_text: null,
			truncated: false
		};
	});
}

// The references, changed one at a time.

/** Letters and figures alone, small and unaccented, as `core` compares words. */
const folded = (text: string) =>
	text
		.normalize('NFKD')
		.replace(/[^\p{L}\p{N}]/gu, '')
		.toLowerCase();
const textOf = (value: FieldValue): string =>
	Array.isArray(value) ? value.map(String).join('; ') : String(value ?? '');
const isEmpty = (value: FieldValue) => textOf(value).trim() === '';

/** The doubts a value typed settles: those about it, and about the whole when the printed words
 * themselves are typed. */
const settles = (part: ReferencePart | undefined, doubt: Doubt) =>
	part === 'printed'
		? doubt.kind === 'several'
		: 'part' in doubt && doubt.part === part && part !== undefined;

function typedValue(column: Field, value: string): FieldValue {
	if (column.kind.type === 'list') {
		return value
			.split(';')
			.map((item) => item.trim())
			.filter(Boolean);
	}
	if (column.kind.type === 'choice' && value && !column.kind.values.includes(value)) {
		throw { id: 'records.not_a_choice' };
	}
	return value.trim();
}

/** Cells of a reference part of whose words went to another: those printed in `words` alone. */
function cellsIn(cells: CitedReference['cells'], words: string, others: string) {
	const [here, there] = [folded(words), folded(others)];
	const goes = (text: string) => {
		const each = folded(text.split(',')[0] ?? '');
		return each !== '' && here.includes(each) && !there.includes(each);
	};
	return cells.map((cell) => ({
		...cell,
		typed: false,
		value: Array.isArray(cell.value)
			? (cell.value as string[]).filter((item) => goes(String(item)))
			: goes(textOf(cell.value))
				? cell.value
				: ''
	}));
}

const missingFrom = (cells: CitedReference['cells']): Doubt[] =>
	(['title', 'date'] as const)
		.filter((part) => cells.every((c) => c.part !== part || isEmpty(c.value)))
		.map((part) => ({ kind: 'missing', part }));

function changed(document: DocumentReferences, at: ReferenceAt, change: ReferenceEdit): void {
	const all = document.references;
	const on = (r: CitedReference, row = 0) =>
		r.rows[row]?.index === at.index && r.rows[row]?.row === at.row;
	const first = all.findIndex((r) => on(r));
	/** The reference whose row this is, whether its first or the rest of it. */
	const holding = all.findIndex((r) => r.rows.some((_, i) => on(r, i)));
	const whole = () => {
		if (first < 0) throw { id: 'reference.none' };
		return all[first];
	};
	const rowHeld = () => {
		const row = all[holding]?.rows.find((_, i) => on(all[holding], i));
		if (!row) throw { id: 'reference.none' };
		return row;
	};
	if (change.kind === 'set' || change.kind === 'put_back') {
		const column = columns.find((c) => c.key === change.key);
		if (!column) throw { id: 'records.no_column' };
		if (column === printed) typeWords(document, all[holding], rowHeld(), change);
		else typeCell(document, whole(), column, change);
	} else if (change.kind === 'leave_out') {
		whole().left_out = change.value;
	} else if (change.kind === 'check') {
		whole().checked = change.value;
	} else if (change.kind === 'join') {
		const rest = whole();
		const before = all[first - 1];
		if (!before) throw { id: 'reference.nothing_before' };
		before.rows.push(...rest.rows);
		for (const cell of before.cells) {
			if (isEmpty(cell.value)) cell.value = rest.cells.find((c) => c.key === cell.key)!.value;
		}
		before.doubts = before.doubts.filter((d) => d.kind !== 'missing');
		all.splice(first, 1);
	} else if (change.kind === 'separate') {
		const cut = holding < 0 ? 0 : all[holding].rows.findIndex((_, i) => on(all[holding], i));
		if (cut < 1) throw { id: 'reference.not_joined' };
		divide(all, holding, all[holding].rows.splice(cut));
	} else if (change.kind === 'split') {
		const row = rowHeld();
		const words = change.second.trim();
		const cut = row.printed.lastIndexOf(words);
		if (!words || cut < 1) throw { id: 'reference.words_not_found' };
		const second = row.printed.slice(cut).trim();
		row.printed = row.printed.slice(0, cut).trim();
		all[holding].doubts = all[holding].doubts.filter((d) => d.kind !== 'several');
		divide(all, holding, [{ ...row, row: row.row + 1, number: 91, printed: second, added: true }]);
	} else if (change.kind === 'add') {
		const words = change.printed.trim();
		if (!words) throw { id: 'reference.no_words' };
		const page = piecesOf(document).find((p) => p.index === at.index);
		if (!page) throw { id: 'reference.none' };
		const after = all.findLastIndex((r) => {
			const last = r.rows[r.rows.length - 1];
			return last.index < at.index || (last.index === at.index && last.row < at.row);
		});
		const cells = allCells({ cells: [] });
		all.splice(after + 1, 0, {
			key: freeKey(all, words, document),
			rows: [
				{ index: at.index, row: at.row, number: 90, piece: page.piece, printed: words, added: true }
			],
			cells,
			doubts: [{ kind: 'unclassified' }, ...missingFrom(cells)],
			checked: false,
			left_out: false,
			to_check: true
		});
	} else {
		if (!whole().rows[0].added) throw { id: 'reference.not_added' };
		all.splice(first, 1);
	}
}

type Typed = Extract<ReferenceEdit, { kind: 'set' | 'put_back' }>;

/** The words of one row typed again, or put back as the model wrote them. */
function typeWords(
	document: DocumentReferences,
	reference: CitedReference,
	row: CitedReference['rows'][number],
	change: Typed
): void {
	const was = rowRead(document, row.index, row.number)?.printed ?? '';
	row.printed = change.kind === 'set' ? change.value.trim() : was;
	row.typed = row.printed !== was ? true : undefined;
	if (change.kind === 'set') {
		reference.doubts = reference.doubts.filter((d) => !settles('printed', d));
	}
}

/** A value typed, or put back as the model wrote it. */
function typeCell(
	document: DocumentReferences,
	reference: CitedReference,
	column: Field,
	change: Typed
): void {
	const cell = reference.cells.find((c) => c.key === column.key)!;
	const before = readAs(document, reference.key);
	const was = before?.cells.find((c) => c.key === column.key)?.value ?? emptyOf(column);
	cell.value = change.kind === 'set' ? typedValue(column, change.value) : was;
	cell.typed = textOf(cell.value) !== textOf(was);
	if (change.kind === 'put_back') {
		reference.doubts = structuredClone(before?.doubts ?? []);
		reference.repeated = structuredClone(before?.repeated);
		return;
	}
	reference.doubts = [
		...reference.doubts.filter((d) => !settles(column.part, d)),
		...missingFrom(reference.cells).filter((d) => 'part' in d && d.part === column.part)
	];
	if (column.part === 'authors') reference.repeated = undefined;
}

/** Gives rows taken from a reference to one of their own after it, each value going with the
 * words that print it. */
function divide(all: CitedReference[], at: number, rows: CitedReference['rows']): void {
	const from = all[at];
	const here = from.rows.map((r) => r.printed).join(' ');
	const there = rows.map((r) => r.printed).join(' ');
	const cells = cellsIn(from.cells, there, here);
	from.cells = from.cells.map((cell, i) => ({
		...cell,
		value: isEmpty(cells[i].value)
			? cell.value
			: Array.isArray(cell.value)
				? (cell.value as string[]).filter((v) => !(cells[i].value as string[]).includes(v))
				: ''
	}));
	from.doubts = [...from.doubts, ...missingFrom(from.cells)];
	all.splice(at + 1, 0, {
		key: freeKey(all, there),
		rows,
		cells,
		doubts: missingFrom(cells),
		checked: false,
		left_out: false,
		to_check: false
	});
}

/** The reference of this key as it was read, before any change. */
const readAs = (document: DocumentReferences, key: string) =>
	read.find((d) => d.source.id === document.source.id)?.references.find((r) => r.key === key);
/** The row read under this number on a page. */
const rowRead = (document: DocumentReferences, index: number, number: number) =>
	read
		.find((d) => d.source.id === document.source.id)
		?.references.flatMap((r) => r.rows)
		.find((row) => row.index === index && row.number === number);

function freeKey(all: CitedReference[], words: string, document?: DocumentReferences): string {
	const name = folded(words.split(/[,. ]/)[0] ?? '') || 'ref';
	const year = /\b(1[5-9]|20)\d\d\b/.exec(words)?.[0] ?? '';
	const end = all[0]?.key.split('.')[1] ?? (document?.source.id === chapterSource.id ? '2' : '1');
	const base = `${name}${year}`;
	for (const letter of ['', 'b', 'c', 'd', 'e']) {
		const key = `${base}${letter}.${end}`;
		if (!all.some((r) => r.key === key)) return key;
	}
	return `${base}z.${end}`;
}

/** The places of the rows on their pages again, what is still to check, and the counts. */
function settle(document: DocumentReferences): void {
	const next = new Map<number, number>();
	for (const row of document.references.flatMap((r) => r.rows)) {
		row.row = next.get(row.index) ?? 0;
		next.set(row.index, row.row + 1);
	}
	for (const r of document.references) {
		const reviewed = r.rows.every((row) => markOf(document.source.id, row.index).reviewed);
		r.to_check = r.doubts.length > 0 && !r.checked && !r.left_out && !reviewed;
	}
	const count = (keep: (r: CitedReference) => boolean) => document.references.filter(keep).length;
	document.counts = {
		...document.counts,
		found: document.references.length,
		included: count((r) => !r.left_out),
		left_out: count((r) => r.left_out),
		to_check: count((r) => r.to_check),
		corrected: count(
			(r) => !r.left_out && (r.cells.some((c) => c.typed) || r.rows.some((w) => w.typed || w.added))
		)
	};
}

/** Every change asked for, in order. */
const asked: { sourceId: string; at: ReferenceAt; change: ReferenceEdit }[] = [];

/** A page's corrected answers, with the changes made on it that stand: an Undo hands back those
 * of before, and the others are made again without the one taken back. */
type Kept = FieldAnswer & { made?: number[] };

/** The document as its pages' standing changes leave it. */
function remade(sourceId: string): DocumentReferences {
	const document = structuredClone(read.find((d) => d.source.id === sourceId));
	if (!document) throw { id: 'job.not_found' };
	asked.forEach(({ sourceId: of, at, change }, n) => {
		if (of !== sourceId) return;
		const [page] = (markOf(sourceId, at.index).fields ?? []) as Kept[];
		if (!page?.made?.includes(n)) return;
		changed(document, at, change);
		settle(document);
	});
	settle(document);
	return document;
}

function edit(a: Record<string, unknown>): null {
	const sourceId = String(a.sourceId);
	const { at, change } = a as { at: ReferenceAt; change: ReferenceEdit };
	const document = structuredClone(left.get(sourceId));
	if (!document) throw { id: 'job.not_found' };
	changed(document, at, change);
	settle(document);
	left.set(sourceId, document);
	const mark = markOf(sourceId, at.index);
	const [page] = (mark.fields ?? []) as Kept[];
	const made = [...(page?.made ?? []), asked.push({ sourceId, at, change }) - 1];
	const fields: Kept[] = [{ ...answersOf(document, at.index)[0], made }];
	marks.set(`${sourceId}/${at.index}`, { ...mark, fields });
	return null;
}

/** A page saved whole: marked reviewed, or put back as it stood before a change. */
function saved(c: Correction): unknown {
	const fields = (c.fields ?? null) as Kept[] | null;
	marks.set(`${c.source_id}/${c.index}`, { reviewed: c.reviewed, fields });
	left.set(c.source_id, remade(c.source_id));
	return {
		setup_id: c.setup_id,
		source_id: c.source_id,
		index: c.index,
		corrected_text: null,
		corrected_fields: fields,
		reviewed: c.reviewed
	};
}

const total = (): ReferenceCounts =>
	[...left.values()]
		.map((d) => d.counts)
		.reduce((sum, c) => ({
			found: sum.found + c.found,
			included: sum.included + c.included,
			left_out: sum.left_out + c.left_out,
			to_check: sum.to_check + c.to_check,
			corrected: sum.corrected + c.corrected,
			pages_without: sum.pages_without + c.pages_without,
			pages_not_read: sum.pages_not_read + c.pages_not_read
		}));

/** Where the file of a job's references goes, under the name and the ending offered. */
function savedAt(a: Record<string, unknown>): string | undefined {
	const { defaultPath = '' } = (a.options ?? {}) as { defaultPath?: string };
	return defaultPath.startsWith(bibliographyJob.name)
		? `C:\\Users\\you\\Documents\\${defaultPath}`
		: undefined;
}

/** The job's own commands. */
export function bibliographyJobCommand(cmd: string, a: Record<string, unknown>): unknown {
	if (cmd === 'plugin:dialog|save') return savedAt(a);
	const corrections = (a.corrections as Correction[] | undefined) ?? [];
	const correction = (a.correction as Correction | undefined) ?? corrections[0];
	if ((a.jobId ?? a.id ?? correction?.job_id) !== BIBLIOGRAPHY_JOB) return undefined;
	const document = left.get(String(a.sourceId));
	switch (cmd) {
		case 'get_job':
			return bibliographyJob;
		case 'source_pieces':
			return document ? pieceViews(document) : [];
		case 'source_text':
			return chapterText;
		case 'piece_preview':
			return pageBytes(Number(a.index));
		case 'piece_thumbnail':
			return { mime: 'image/svg+xml', data: base64(drawnPage(Number(a.index))) };
		case 'job_scores':
			return { total: [], sources: [] };
		case 'job_progress':
			return progressOf([...left.values()].flatMap(pieceViews), a.sources as string[]);
		case 'job_outputs': {
			const written = bibliographyJob.sources.flatMap((source) => {
				const stem = source.path.replace(/\.[^.\\/]+$/, '');
				return ['bib', 'xlsx', 'provenance.json'].map((end) => `${stem}.analysis.${end}`);
			});
			return { files: written, unplaced: null };
		}
		case 'document_references':
			return document;
		case 'edit_reference':
			return edit(a);
		case 'save_correction':
			return saved(correction!);
		case 'save_corrections':
			return corrections.map(saved);
		case 'reference_counts': {
			const counted: JobReferences = {
				total: total(),
				documents: [...left.values()].map((d) => ({ source_id: d.source.id, counts: d.counts }))
			};
			return counted;
		}
		case 'export_references': {
			window.__kalamuReferencesWritten = { format: String(a.format), path: String(a.path) };
			const written: ReferencesWritten = {
				counts: total(),
				lost: {
					unclassified: 0,
					unknown_authors: 0,
					untitled: 0,
					year_letters: 0,
					access_dates: a.format === 'xlsx' ? 0 : 1,
					names_with_comma: 0,
					own_columns: 0
				},
				renamed: []
			};
			return written;
		}
		default:
			return undefined;
	}
}

// New job: publications to choose pages in.

const FOLDER = 'C:\\Archives\\Publications';
/** What *Add files* gives under `?publications`, and where each prints its bibliography. */
const PUBLICATIONS: { name: string; count: number; printed: PrintedAt }[] = [
	{
		name: 'diallo-kone-2021.pdf',
		count: 25,
		printed: { pages: [{ first: 22, last: 25 }], headings: ['References'] }
	},
	{
		name: 'fall-2012.pdf',
		count: 312,
		printed: { pages: [{ first: 289, last: 308 }], headings: ['Sources et bibliographie'] }
	},
	{ name: 'keita-2010.pdf', count: 14, printed: { pages: [], without_text: true } }
];

/** The files *Add files* gives, or none for the sample data's usual ones. */
export const publicationsPicked = (): string[] | null =>
	flag('publications') ? PUBLICATIONS.map((p) => `${FOLDER}\\${p.name}`) : null;

/** One of them as Kalamu reads it once added. */
export function publicationRead(path: string, id: string): InspectedFile | null {
	const known = PUBLICATIONS.find((p) => path === `${FOLDER}\\${p.name}`);
	if (!known) return null;
	const source: SourceFile = {
		...recordsSource,
		id,
		path,
		file_name: known.name,
		sha256: id.slice(-4).repeat(16),
		size_bytes: known.count * 41_000,
		page_count: known.count
	};
	return { path, source, warnings: [], error: null, pieces: null };
}

/** Pages typed as `24-31, 60`, read as `core::page_ranges` reads them. */
function typed(source: SourceFile, text: string): PageRange[] {
	const file = source.file_name;
	const count = source.page_count;
	const ranges = text
		.split(/[,;]/)
		.map((item) => item.trim())
		.filter(Boolean)
		.map((item) => {
			const found = /^(?:\p{L}|[.\s])*(\d+)(?:\s*[-–—]\s*(\d+))?$/u.exec(item);
			const [first, last] = [Number(found?.[1]), Number(found?.[2] ?? found?.[1])];
			if (!found || first < 1 || last < first) {
				throw { id: 'source.pages_unreadable', params: { file, pages: item } };
			}
			return { first, last };
		})
		.sort((a, b) => a.first - b.first);
	const beyond = ranges.find((r) => count !== null && r.last > count);
	if (beyond) throw { id: 'source.no_such_page', params: { file, pages: String(beyond.last) } };
	return ranges.length === 1 && ranges[0].first === 1 && ranges[0].last === count ? [] : ranges;
}

/** The commands New job asks about the pages of a file. */
export function pagesCommand(cmd: string, a: Record<string, unknown>): unknown {
	const source = a.source as SourceFile | undefined;
	switch (cmd) {
		case 'typed_pages':
			return typed(source!, String(a.typed));
		case 'bibliography_pages': {
			const known = PUBLICATIONS.find((p) => p.name === source?.file_name);
			const found: PrintedAt = known?.printed ?? { pages: [] };
			// Long enough to be seen looking, as a thesis takes the app.
			return new Promise((done) => setTimeout(() => done(found), known ? 250 : 20));
		}
		default:
			return undefined;
	}
}
