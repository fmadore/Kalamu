// What New job's diagram shows: the steps of a task's work, with the researcher's own files once
// they are added, and the measures its drawings are laid out by. Pure, so it is tested without
// the app; PipelineDiagram.svelte shows them, each step drawn by PipelineDrawing.svelte or laid out by
// PipelineLayout.svelte.

import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { listNames, type Messages } from './i18n/index.js';
import { duration } from './fileNotes.js';
import type { Mode, YoutubeAsk } from './newJob.js';
import { pagesToRead, pagesWords } from './pageRanges.js';

/** The drawing a step is shown by. */
export type Art =
	| 'stack'
	| 'pages'
	| 'read'
	| 'place'
	| 'joined'
	| 'searchable'
	| 'whole'
	| 'fields'
	| 'table'
	| 'answers'
	| 'rows'
	| 'wave'
	| 'cut'
	| 'transcribe'
	| 'transcript'
	| 'link'
	| 'send'
	| 'watch'
	| 'entries'
	| 'combine'
	| 'toc'
	| 'ocr'
	| 'correct'
	| 'compare'
	| 'text'
	| 'translate'
	| 'beside';

const LAID_OUT = [
	'toc',
	'fields',
	'table',
	'answers',
	'rows',
	'link',
	'send'
] as const satisfies Art[];

/** The steps laid out as tables, cards or words, by PipelineLayout; the others are pictures. */
export type LaidOut = (typeof LAID_OUT)[number];

export function isLaidOut(art: Art): art is LaidOut {
	return (LAID_OUT as readonly Art[]).includes(art);
}

/** `detail` names the user's file, in mono; `note` adds what the step does with it; `also`
 * marks a second result beside the one before it rather than a step after it. */
export type Stage = { art: Art; caption: string; detail?: string[]; note?: string; also?: boolean };

/** A file added to the job, with how many pieces a recording is sent in. */
export type DiagramSource = SourceFile & { pieces: number | null };

/** What the diagram is drawn for: the task, the files and the choices made. */
export interface Diagram {
	mode: Mode;
	/** What a YouTube video is asked for; a transcript when absent. */
	ask?: YoutubeAsk;
	files: InspectedFile[];
	/** The chosen prompt's fields, for an analysis or a table of contents' entries; for records,
	 * the columns of their repeating group. */
	fields: string[];
	/** Whether the analysis is records: one row per entry, read page by page. */
	records?: boolean;
	/** Whether those entries are the works publications cite. */
	bibliography?: boolean;
	/** Names of the chosen models. */
	models: string[];
	/** Names of the models that combine a table of contents' pages. */
	mergeModels: string[];
	/** Names of the chosen models that report where text sits, so a searchable PDF can be
	 * written: none when they return text only. */
	searchable: string[];
	/** Names of the chosen transcription models that give no timestamps (GPT Transcribe). */
	untimed?: string[];
	/** How long a recording's pieces are with the models chosen, in minutes; twenty while not
	 * known. */
	pieceMinutes?: number;
}

/** The files read, each with its pieces. */
export function diagramSources(files: InspectedFile[]): DiagramSource[] {
	return files.flatMap((f) => (f.source ? [{ ...f.source, pieces: f.pieces }] : []));
}

/** Pages read of the first file as pieces, those chosen where some were: a spread split in two
 * counts twice; an image is one. Three before any file is added. */
export function pageCount(first: DiagramSource | undefined): number {
	return first ? (pagesToRead(first) ?? 1) * (first.split_spreads ? 2 : 1) : 3;
}

/** The pieces a recording is sent in; three before any is added. */
export function pieceCount(first: DiagramSource | undefined): number {
	return first?.pieces ?? 3;
}

/** The closed questions shown: the set's as it asks them, or stand-ins until one is chosen. */
export function questionsOf(questions: string[], m: Messages): string[] {
	return questions.length > 0 ? questions : [1, 2, 3].map((n) => m.pipeline.question(n));
}

/** The fields shown: the prompt's, or examples until one with fields is chosen. */
export function fieldNamesOf(fields: string[], m: Messages): string[] {
	return fields.length > 0 ? fields : m.pipeline.exampleFields;
}

/** The steps of the task's work, in order, with the researcher's own file named. */
export function stagesFor(d: Diagram, m: Messages): Stage[] {
	const sources = diagramSources(d.files);
	const first = sources[0];
	const more = sources.length > 1 ? m.pipeline.moreFiles(sources.length - 1) : undefined;
	const model = d.models.length === 1 ? d.models[0] : m.pipeline.theModel;
	const merger = d.mergeModels.length === 1 ? d.mergeModels[0] : m.pipeline.theModel;
	const untimed = d.untimed ?? [];
	/** Whether a chosen model reports where text sits; the others give text only. */
	const placed = d.searchable.length > 0;
	/** Under the reading: that it notes where text sits (and which model, when not all do), or
	 * that it gives text only. */
	const placeNote =
		placed && d.searchable.length === d.models.length
			? m.pipeline.extractPlace
			: placed
				? m.pipeline.extractPlaces(listNames(d.searchable))
				: d.models.length > 0
					? m.pipeline.extractTextOnly
					: undefined;
	/** A file's name, then its size as the file list shows it. */
	const fileDetail = first
		? [
				first.file_name,
				pagesWords(first, m),
				first.duration_ms ? duration(Number(first.duration_ms), m) : ''
			].filter(Boolean)
		: undefined;
	const pieces = pieceCount(first);
	const ask = d.ask ?? 'transcript';
	const spreads = first?.split_spreads ? m.pipeline.extractSpreads : undefined;
	/** The works a publication cites, read on the pages of its bibliography. */
	const references: Stage[] = [
		{ art: 'stack', caption: m.pipeline.referencesSource, detail: fileDetail },
		{
			art: 'pages',
			caption: first?.chosen_pages?.length
				? m.pipeline.referencesChosen
				: m.pipeline.referencesPages,
			note: spreads
		},
		{
			art: 'read',
			caption: m.pipeline.referencesRead(model),
			note: m.pipeline.referencesContext
		},
		{ art: 'rows', caption: m.pipeline.referencesTable, note: more }
	];

	switch (d.mode) {
		case 'text_extraction':
			return [
				{ art: 'stack', caption: m.pipeline.extractSource, detail: fileDetail },
				{ art: 'pages', caption: m.pipeline.extractSplit, note: spreads },
				{ art: placed ? 'place' : 'read', caption: m.pipeline.extractRead(model), note: placeNote },
				{
					art: 'joined',
					caption: first?.pages?.length ? m.pipeline.extractJoinDocument : m.pipeline.extractJoin,
					note: more
				},
				...(placed
					? [
							{
								art: 'searchable' as const,
								caption: m.pipeline.extractSearchable,
								note: m.pipeline.extractPdfOnly,
								also: true
							}
						]
					: [])
			];
		case 'references':
			return references;
		case 'analysis':
			if (d.bibliography) return references;
			// Records read each page on their own, as an extraction does, and give a row per entry.
			if (d.records) {
				return [
					{ art: 'stack', caption: m.pipeline.recordsSource, detail: fileDetail },
					{ art: 'pages', caption: m.pipeline.extractSplit, note: spreads },
					{ art: 'read', caption: m.pipeline.recordsRead(model) },
					{ art: 'rows', caption: m.pipeline.recordsTable, note: more }
				];
			}
			return [
				{ art: 'whole', caption: m.pipeline.analysisWhole, detail: fileDetail },
				{ art: 'fields', caption: m.pipeline.analysisFill(model) },
				{ art: 'table', caption: m.pipeline.analysisTable }
			];
		case 'audio_transcription':
			return [
				{ art: 'wave', caption: m.pipeline.audioSource, detail: fileDetail },
				{
					art: 'cut',
					caption: first?.pieces
						? m.pipeline.audioCut(pieces, d.pieceMinutes ?? 20)
						: m.pipeline.audioCutExample
				},
				{ art: 'transcribe', caption: m.pipeline.audioRead(model) },
				{
					art: 'transcript',
					caption:
						untimed.length === 0
							? m.pipeline.audioJoin
							: untimed.length === d.models.length
								? m.pipeline.audioJoinUntimed
								: m.pipeline.audioJoinSome(listNames(untimed)),
					note: pieces > 1 ? m.pipeline.audioSpeakers : more
				}
			];
		case 'contents':
			return [
				{ art: 'stack', caption: m.pipeline.contentsSource, detail: fileDetail },
				{
					art: 'entries',
					caption: m.pipeline.contentsRead(model),
					note: m.pipeline.contentsContinues
				},
				{ art: 'combine', caption: m.pipeline.contentsMerge(merger) },
				{ art: 'toc', caption: m.pipeline.contentsTable, note: more }
			];
		case 'text_correction':
			return [
				{ art: 'ocr', caption: m.pipeline.correctionSource, detail: fileDetail },
				{ art: 'pages', caption: m.pipeline.correctionSplit },
				{ art: 'correct', caption: m.pipeline.correctionRead(model) },
				{ art: 'compare', caption: m.pipeline.correctionCompare, note: more }
			];
		case 'translation':
			return [
				{ art: 'text', caption: m.pipeline.translationSource, detail: fileDetail },
				{ art: 'pages', caption: m.pipeline.correctionSplit },
				{ art: 'translate', caption: m.pipeline.translationRead(model) },
				{ art: 'beside', caption: m.pipeline.translationBeside, note: more }
			];
		case 'youtube':
			return [
				{
					art: 'link',
					caption: m.pipeline.youtubeSource,
					detail: first?.title ? [first.title] : undefined
				},
				{ art: 'send', caption: m.pipeline.youtubeSend },
				{ art: 'watch', caption: m.pipeline.youtubeRead(model) },
				// A transcript is drawn as one; a description or a summary as an analysis's fields;
				// closed questions as a table of probabilities.
				ask === 'quick_decision'
					? { art: 'answers', caption: m.pipeline.youtubeAnswer[ask], note: more }
					: ask === 'description' || ask === 'summary'
						? { art: 'fields', caption: m.pipeline.youtubeAnswer[ask], note: more }
						: { art: 'transcript', caption: m.pipeline.youtubeAnswer[ask], note: more }
			];
		case 'quick_decision':
			return [
				{
					art: first?.kind === 'audio' ? 'wave' : first?.kind === 'video' ? 'watch' : 'stack',
					caption: m.pipeline.decisionSource,
					detail: fileDetail
				},
				{ art: 'read', caption: m.pipeline.decisionRead(model), note: m.pipeline.decisionPieces },
				{ art: 'answers', caption: m.pipeline.decisionTable, note: more }
			];
	}
}

// The drawings' measures, on a 140 × 72 grid.
export const W = 140;
/** A waveform's bars, how far apart, and the gap where it is cut. */
export const BARS = 32;
export const BAR_STEP = 3.5;
export const CUT_GAP = 6;
/** Where a page's text was misread, as [line, x, width] on a sheet's lines. */
export const FLAWS = [
	[1, 14, 8],
	[3, 8, 10],
	[5, 18, 7]
];

/** Left edges of `n` boxes `w` wide, `gap` apart, centred. */
export function row(n: number, w: number, gap: number): number[] {
	return Array.from({ length: n }, (_, i) => (W - (n * w + (n - 1) * gap)) / 2 + i * (w + gap));
}

/** The bars where a recording shown in `pieces` pieces is cut. */
export function cutsOf(pieces: number): number[] {
	return Array.from({ length: pieces - 1 }, (_, i) => Math.round(((i + 1) * BARS) / pieces));
}

/** The waveform's bars' heights, quiet where the recording is cut. */
export function barsOf(cuts: number[]): number[] {
	return Array.from({ length: BARS }, (_, k) =>
		cuts.some((c) => k === c || k === c - 1)
			? 2
			: 4 + Math.round(24 * Math.abs(Math.sin(k * 1.7) * Math.cos(k * 0.45)))
	);
}

/** Which piece bar `k` falls in. */
export function pieceOf(cuts: number[], k: number): number {
	return cuts.filter((c) => k >= c).length;
}

/** Where the waveform starts, centred with its cuts. */
export function waveLeft(pieces: number): number {
	return (W - (BARS * BAR_STEP + (pieces - 1) * CUT_GAP)) / 2;
}

/** The video's link without its scheme, or a stand-in until one is added. */
export function videoOf(first: DiagramSource | undefined): string {
	return first?.path.replace(/^https?:\/\/(www\.)?/, '') ?? 'youtube.com/watch?v=…';
}

/** A table of contents' rows: stand-in entries, with pages that run over the first pages. */
export function tocRows(pages: number, m: Messages): { title: string; pages: string }[] {
	return m.pipeline.exampleEntries.map((title, r) => ({
		title,
		pages: [pages > 2 ? '1, 3' : '1', '2', String(Math.max(pages, 3))][r] ?? ''
	}));
}

/** The pages of a records table's rows: two entries on the first page read, then the next
 * page's first, or a third entry when there is only one page. `numbers` are the pages read when
 * they are not all of them; they are counted from 1 otherwise. */
export function recordPages(pages: number, numbers: number[] = []): string[] {
	const at = (j: number) => String(numbers[j] ?? j + 1);
	return [at(0), at(0), at(pages > 1 ? 1 : 0)];
}

/** The table's rows: the user's documents, or stand-ins until there are some (`videos`: for a
 * job that reads YouTube videos). */
export function tableRows(sources: DiagramSource[], m: Messages, videos = false): string[] {
	const standIn = videos ? m.pipeline.video : m.pipeline.document;
	return sources.length > 0
		? sources.slice(0, sources.length > 3 ? 2 : 3).map((s) => s.file_name)
		: [1, 2, 3].map((n) => standIn(n));
}

/** Example answers for the table of closed questions: probabilities, row by row. */
export const EXAMPLE_ANSWERS = [
	[0.96, 0.08, 0.71],
	[0.12, 0.88, 0.64],
	[0.91, 0.35, 0.07]
];
