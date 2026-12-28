import { describe, expect, it } from 'vitest';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { source } from './dev/mockJobs.js';
import { en } from './i18n/en/index.js';
import {
	barsOf,
	BARS,
	cutsOf,
	diagramSources,
	pageCount,
	pieceOf,
	questionsOf,
	recordPages,
	row,
	stagesFor,
	tableRows,
	tocRows,
	videoOf,
	W,
	type Diagram
} from './pipeline.js';

const file = (over: Partial<SourceFile> = {}, pieces: number | null = null): InspectedFile => ({
	path: source.path,
	source: { ...source, ...over },
	warnings: [],
	error: null,
	pieces
});
const diagram = (over: Partial<Diagram>): Diagram => ({
	mode: 'text_extraction',
	files: [],
	fields: [],
	models: [],
	mergeModels: [],
	searchable: [],
	...over
});
const arts = (d: Diagram) => stagesFor(d, en).map((s) => s.art);

describe('New job’s diagram', () => {
	it('joins the pages of a document of images into one text for the document', () => {
		const joined = (files: InspectedFile[]) =>
			stagesFor(diagram({ files }), en).find((s) => s.art === 'joined')?.caption;
		expect(joined([file()])).toBe(en.pipeline.extractJoin);
		const page = { id: 'p', path: 'a.jpg', file_name: 'a.jpg', sha256: 'x', size_bytes: 1 };
		const pages = [{ ...page, frames: 1 }];
		const doc: InspectedFile = { ...file(), source: { ...source, kind: 'image', pages } };
		expect(joined([doc])).toBe(en.pipeline.extractJoinDocument);
	});

	it('says a transcript has no timestamps when the model gives none (I11)', () => {
		const audio = (over: Partial<Diagram>) =>
			stagesFor(diagram({ mode: 'audio_transcription', ...over }), en).at(-1)?.caption;
		expect(audio({ models: ['Voxtral'] })).toBe('Joined into one transcript, with timestamps');
		expect(audio({ models: ['GPT Transcribe'], untimed: ['GPT Transcribe'] })).toBe(
			'Joined into one transcript'
		);
		expect(audio({ models: ['Voxtral', 'GPT Transcribe'], untimed: ['GPT Transcribe'] })).toBe(
			'Joined into one transcript, with timestamps except from GPT Transcribe'
		);
	});

	it('reads a scan page by page, and adds a searchable PDF when a model places the text', () => {
		expect(arts(diagram({ models: ['Flash'] }))).toEqual(['stack', 'pages', 'read', 'joined']);
		const placed = stagesFor(diagram({ models: ['Flash'], searchable: ['Flash'] }), en);
		expect(placed.map((s) => s.art)).toEqual(['stack', 'pages', 'place', 'joined', 'searchable']);
		expect(placed[2].note).toBe(en.pipeline.extractPlace);
		expect(placed[4].also).toBe(true);
	});

	it('names the models that place the text when not all of them do', () => {
		const some = stagesFor(diagram({ models: ['Flash', 'OCR'], searchable: ['OCR'] }), en);
		expect(some[2].note).toBe(en.pipeline.extractPlaces('OCR'));
		expect(some[2].caption).toBe(en.pipeline.extractRead(en.pipeline.theModel));
	});

	it('names the researcher’s file and how many more there are', () => {
		const stages = stagesFor(
			diagram({ files: [file({ page_count: 12 }), file({ file_name: 'b.pdf' })] }),
			en
		);
		expect(stages[0].detail).toEqual([source.file_name, en.newJob.pages(12)]);
		expect(stages[3].note).toBe(en.pipeline.moreFiles(1));
	});

	it('draws every task', () => {
		expect(arts(diagram({ mode: 'analysis' }))).toEqual(['whole', 'fields', 'table']);
		expect(arts(diagram({ mode: 'audio_transcription' }))).toEqual([
			'wave',
			'cut',
			'transcribe',
			'transcript'
		]);
		expect(arts(diagram({ mode: 'contents' }))).toEqual(['stack', 'entries', 'combine', 'toc']);
		expect(arts(diagram({ mode: 'text_correction' }))).toEqual([
			'ocr',
			'pages',
			'correct',
			'compare'
		]);
		expect(arts(diagram({ mode: 'translation' }))).toEqual([
			'text',
			'pages',
			'translate',
			'beside'
		]);
		expect(arts(diagram({ mode: 'youtube' }))).toEqual(['link', 'send', 'watch', 'transcript']);
	});

	it('ends a video’s reading with what it was asked for (#476)', () => {
		const last = (ask: Diagram['ask']) => stagesFor(diagram({ mode: 'youtube', ask }), en).at(-1);
		expect(last('visual_notes')).toMatchObject({
			art: 'transcript',
			caption: en.pipeline.youtubeAnswer.visual_notes
		});
		expect(last('description')).toMatchObject({
			art: 'fields',
			caption: en.pipeline.youtubeAnswer.description
		});
		expect(last('summary')?.art).toBe('fields');
		expect(last('quick_decision')).toMatchObject({
			art: 'answers',
			caption: en.pipeline.youtubeAnswer.quick_decision
		});
		// Whatever is asked, the whole video is watched, its picture with its sound.
		const watch = stagesFor(diagram({ mode: 'youtube', ask: 'summary', models: ['Gemini'] }), en);
		expect(watch[2].caption).toBe(en.pipeline.youtubeRead('Gemini'));
		expect(watch[2].caption).toContain('picture');
	});

	it('reads records page by page and gives a row per entry with its page', () => {
		const records = stagesFor(
			diagram({
				mode: 'analysis',
				records: true,
				models: ['Flash'],
				files: [file({ page_count: 4, split_spreads: true }), file({ file_name: 'b.pdf' })]
			}),
			en
		);
		expect(records.map((s) => s.art)).toEqual(['stack', 'pages', 'read', 'rows']);
		expect(records.map((s) => s.caption)).toEqual([
			en.pipeline.recordsSource,
			en.pipeline.extractSplit,
			en.pipeline.recordsRead('Flash'),
			en.pipeline.recordsTable
		]);
		expect(records[1].note).toBe(en.pipeline.extractSpreads);
		expect(records[3].note).toBe(en.pipeline.moreFiles(1));
		// Not the analysis read whole, one row per document.
		const captions = records.map((s) => s.caption);
		expect(captions).not.toContain(en.pipeline.analysisWhole);
		expect(captions).not.toContain(en.pipeline.analysisTable);
		expect(recordPages(3)).toEqual(['1', '1', '2']);
		expect(recordPages(1)).toEqual(['1', '1', '1']);
	});

	it('reads the works a publication cites on the pages chosen, each with the page before', () => {
		const paper = { file_name: 'thesis.pdf', page_count: 312 };
		const chosen = { ...paper, chosen_pages: [{ first: 289, last: 308 }] };
		const stages = (over: Partial<Diagram>) =>
			stagesFor(diagram({ mode: 'references', models: ['Flash'], ...over }), en);
		const whole = stages({ files: [file(paper)] });
		expect(whole.map((s) => s.art)).toEqual(['stack', 'pages', 'read', 'rows']);
		expect(whole[0].detail).toEqual(['thesis.pdf', '312 pages']);
		expect(whole[1].caption).toBe(en.pipeline.referencesPages);
		const some = stages({ files: [file(chosen), file()] });
		expect(some[0].detail).toEqual(['thesis.pdf', 'pages 289–308 of 312']);
		expect(some[1].caption).toBe(en.pipeline.referencesChosen);
		expect(some[2]).toMatchObject({
			caption: en.pipeline.referencesRead('Flash'),
			note: en.pipeline.referencesContext
		});
		expect(some[3].note).toBe(en.pipeline.moreFiles(1));
		// The same steps where the researcher's own analysis of a text is one of a bibliography.
		expect(
			stages({ mode: 'analysis', records: true, bibliography: true, files: [file(chosen)] })
		).toEqual(stages({ files: [file(chosen)] }));
		const [first] = diagramSources([file(chosen)]);
		expect(pageCount(first)).toBe(20);
		expect(recordPages(20, [289, 290, 291])).toEqual(['289', '289', '290']);
	});

	it('counts a recording’s pieces and a scan’s pages, spreads twice', () => {
		const heard = stagesFor(diagram({ mode: 'audio_transcription', files: [file({}, 4)] }), en);
		expect(heard[1].caption).toBe(en.pipeline.audioCut(4, 20));
		// At the length the chosen models are sent, once the estimate has said it.
		const hour = stagesFor(
			diagram({ mode: 'audio_transcription', files: [file({}, 3)], pieceMinutes: 60 }),
			en
		);
		expect(hour[1].caption).toBe('Cut at pauses into 3 pieces of about 60 min');
		expect(heard[3].note).toBe(en.pipeline.audioSpeakers);
		const [spread] = diagramSources([file({ page_count: 5, split_spreads: true })]);
		expect(pageCount(spread)).toBe(10);
		expect(pageCount(undefined)).toBe(3);
	});

	it('lays its drawings out on the grid', () => {
		const xs = row(3, 22, 8);
		expect(xs).toEqual([29, 59, 89]);
		expect(xs[2] + 22 + xs[0]).toBe(W);
		const cuts = cutsOf(3);
		expect(cuts).toEqual([11, 21]);
		const bars = barsOf(cuts);
		expect(bars).toHaveLength(BARS);
		expect([bars[10], bars[11], bars[20], bars[21]]).toEqual([2, 2, 2, 2]);
		expect([pieceOf(cuts, 0), pieceOf(cuts, 11), pieceOf(cuts, 31)]).toEqual([0, 1, 2]);
	});

	it('draws a quick decision as questions asked and a table of their answers', () => {
		const stages = (over: Partial<Diagram>) =>
			stagesFor(diagram({ mode: 'quick_decision', models: ['d1-2B'], ...over }), en);
		expect(stages({}).map((s) => s.art)).toEqual(['stack', 'read', 'answers']);
		expect(stages({})[1].caption).toBe(en.pipeline.decisionRead('d1-2B'));
		expect(stages({ files: [file({ kind: 'audio' })] })[0].art).toBe('wave');
		expect(stages({ files: [file({ kind: 'video' })] })[0].art).toBe('watch');
		expect(questionsOf(['Is this page handwritten?'], en)).toEqual(['Is this page handwritten?']);
		expect(questionsOf([], en)).toEqual(['Question 1', 'Question 2', 'Question 3']);
	});

	it('stands in for what the researcher has not added yet', () => {
		expect(tableRows([], en, true)).toEqual(['Video 1', 'Video 2', 'Video 3']);
		expect(tableRows([], en)).toEqual(['Document 1', 'Document 2', 'Document 3']);
		expect(tocRows(2, en).map((r) => r.pages)).toEqual(
			['1', '2', '3'].slice(0, en.pipeline.exampleEntries.length)
		);
		expect(videoOf(undefined)).toBe('youtube.com/watch?v=…');
		const [video] = diagramSources([file({ path: 'https://www.youtube.com/watch?v=x' })]);
		expect(videoOf(video)).toBe('youtube.com/watch?v=x');
	});
});
