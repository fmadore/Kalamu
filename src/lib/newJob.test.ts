import { describe, expect, it } from 'vitest';
import type { DerivedFrom } from './bindings/DerivedFrom.js';
import type { InputKind } from './bindings/InputKind.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import rulesJson from './dev/taskRules.json';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { Refused } from './bindings/Refused.js';
import {
	askOf,
	suggestedPreset,
	detailOf,
	documentExtensions,
	draftsOf,
	followingAnalysis,
	formPipeline,
	jobSettings,
	LAYOUT_FORMATS,
	nameOfFile,
	pagesPerCallOf,
	PDF_FORMATS,
	pdfReach,
	promptsOf,
	readersOf,
	readsKind,
	readsReferences,
	type Rules,
	rulesFor,
	suggestName,
	suggestionFits,
	taskExtensions,
	taskOf,
	TIMED_FORMATS,
	togetherOf,
	videoTask,
	YOUTUBE_ASKS,
	youtubePreset
} from './newJob.js';
import { forgetForm, formToOpen, keepForm, type NewJobForm } from './newJobForm.svelte.js';
import type { SetupRequest } from './bindings/SetupRequest.js';

/** The engine's rules for the bundled catalogue, written by `cargo test`. */
const rules = rulesJson as Rules;
const rule = (task: Task) => rulesFor(rules, task);

const sampleRequest = (
	provider = 'gemini',
	model = 'gemini-helium',
	preset_id: string | null = 'p'
): SetupRequest => ({
	provider,
	model,
	preset_id,
	label: null,
	options: { temperature: null, diarize: false, timestamps: false, speakers: null }
});

describe('new job form', () => {
	it('names jobs after what was added', () => {
		expect(
			suggestName(
				['C:\\Archives\\Bulletin'],
				['C:\\Archives\\Bulletin\\a.pdf', 'C:\\Archives\\Bulletin\\b.pdf']
			)
		).toBe('Bulletin');
		expect(suggestName(['C:\\x\\lettre.jpg'], ['C:\\x\\lettre.jpg'])).toBe('lettre.jpg');
	});

	it('suggests the name again once the file it came from is removed', () => {
		const entry = (path: string): InspectedFile => ({
			path,
			source: { file_name: path.split('\\').pop()! } as SourceFile,
			warnings: [],
			error: null,
			pieces: null
		});
		const issue = entry('C:\\Newspapers\\1911-04-05.pdf');
		expect(suggestionFits('bulletin-page.jpg', [issue], false)).toBe(false);
		expect(suggestionFits('1911-04-05.pdf', [issue], false)).toBe(true);
		expect(suggestionFits('Newspapers', [issue], false)).toBe(true);
		expect(suggestionFits('anything', [], false)).toBe(false);
		const frozen = entry('C:\\data\\1911-04-05.txt');
		expect(nameOfFile(frozen, true)).toBe('1911-04-05');
		// A text Kalamu made of an imported transcript, New job taking other files besides it.
		const made = { ...frozen, source: { ...frozen.source!, derived_from: {} as DerivedFrom } };
		expect(nameOfFile(made, false)).toBe('1911-04-05');
		expect(nameOfFile(frozen, false)).toBe('1911-04-05.txt');
		expect(suggestionFits('1911-02-15', [frozen], true)).toBe(false);
	});

	it('offers the tasks that read files dropped on the wrong one', () => {
		const file = (file_name: string, kind: Refused['kind'], folder = false): Refused => ({
			path: `C:/data/${file_name}`,
			file_name,
			kind,
			folder
		});
		const interview = file('interview.mp3', 'audio');
		expect(readersOf(rules, [interview], 'text_extraction')).toEqual([
			'audio_transcription',
			'quick_decision'
		]);
		// A scan dropped on a transcription can be read, corrected… whatever reads images.
		const offered = readersOf(rules, [file('page.jpg', 'image')], 'audio_transcription');
		expect(offered).toContain('text_extraction');
		expect(offered).not.toContain('audio_transcription');
		// A recording and a scan together: only a quick decision reads both.
		expect(readersOf(rules, [interview, file('page.jpg', 'image')], 'analysis')).toEqual([
			'quick_decision'
		]);
		// A folder or an archive: nothing to offer.
		expect(readersOf(rules, [file('letters.zip', null)], 'text_extraction')).toEqual([]);
		expect(readersOf(rules, [file('empty', null, true)], 'text_extraction')).toEqual([]);
	});

	it('suggests the prompt made for images when every file is one', () => {
		const inspected = (kind: SourceFile['kind']) =>
			({ path: `a.${kind}`, source: { kind } as SourceFile }) as InspectedFile;
		const preset = (id: string, made_for?: SourceFile['kind']): Preset => ({
			id,
			task: 'analysis',
			name: id,
			description: '',
			instructions: '',
			user_prompt: '',
			builtin: true,
			modified: false,
			...(made_for ? { made_for } : {})
		});
		const presets = [
			preset('analysis.summary_research'),
			preset('analysis.image_description', 'image')
		];
		expect(suggestedPreset(presets, [])).toBe('analysis.summary_research');
		expect(suggestedPreset(presets, [inspected('image'), inspected('image')])).toBe(
			'analysis.image_description'
		);
		expect(suggestedPreset(presets, [inspected('image'), inspected('pdf')])).toBe(
			'analysis.summary_research'
		);
		expect(suggestedPreset([], [inspected('image')])).toBeNull();
	});
});

describe('what a quick decision’s level of detail changes', () => {
	const of = (...kinds: InputKind[]) => kinds.map((kind) => ({ kind }));

	it('is the reading of pictures and pages, of a video’s picture, or of both', () => {
		expect(detailOf('quick_decision', [])).toBe('pages');
		expect(detailOf('quick_decision', of('pdf', 'image', 'text'))).toBe('pages');
		expect(detailOf('quick_decision', of('video', 'audio'))).toBe('videos');
		expect(detailOf('quick_decision', of('image', 'video'))).toBe('both');
		expect(detailOf('youtube', [])).toBe('videos');
		expect(detailOf('youtube', of('youtube'))).toBe('videos');
	});

	it('is nothing for texts and recordings, which have no picture', () => {
		expect(detailOf('quick_decision', of('text', 'audio'))).toBeUndefined();
	});
});

describe('a YouTube video asked for more than its words (#476)', () => {
	const preset = (id: string, task: Task, made_for?: SourceFile['kind']): Preset => ({
		id,
		task,
		name: id,
		description: '',
		instructions: '',
		user_prompt: '',
		builtin: true,
		modified: false,
		...(made_for ? { made_for } : {})
	});
	const transcription = [
		preset('audio_transcription.interview', 'audio_transcription'),
		preset('audio_transcription.translate_english', 'audio_transcription'),
		preset('audio_transcription.video_visual_notes', 'audio_transcription', 'youtube')
	];
	const analysis = [
		preset('analysis.summary_research', 'analysis'),
		preset('analysis.video_description', 'analysis', 'youtube'),
		preset('analysis.video_summary', 'analysis', 'youtube')
	];

	it('makes a transcript a transcription and a description or a summary an analysis', () => {
		expect(YOUTUBE_ASKS.map((a) => [a.ask, taskOf('youtube', a.ask)])).toEqual([
			['transcript', 'audio_transcription'],
			['visual_notes', 'audio_transcription'],
			['description', 'analysis'],
			['summary', 'analysis'],
			['quick_decision', 'quick_decision']
		]);
		expect(taskOf('youtube')).toBe('audio_transcription');
		// Every task a video is asked for reads YouTube links, as the engine's rules say.
		for (const { task } of YOUTUBE_ASKS) expect(rule(task).sources).toContain('youtube');
		expect(videoTask('text_extraction')).toBe(false);
	});

	it('chooses the prompt made for what is asked, and a plain transcript’s otherwise', () => {
		expect(youtubePreset(transcription, 'transcript')).toBe('audio_transcription.interview');
		expect(youtubePreset(transcription, 'visual_notes')).toBe(
			'audio_transcription.video_visual_notes'
		);
		expect(youtubePreset(analysis, 'description')).toBe('analysis.video_description');
		expect(youtubePreset(analysis, 'summary')).toBe('analysis.video_summary');
		// Files are never suggested a video's prompt.
		const video = { path: 'x', source: { kind: 'youtube' } as SourceFile } as InspectedFile;
		expect(suggestedPreset(transcription, [video])).toBe('audio_transcription.interview');
	});

	it('reads a saved pipeline’s prompt back as what it asks a video for', () => {
		expect(askOf('audio_transcription', 'audio_transcription.video_visual_notes')).toBe(
			'visual_notes'
		);
		expect(askOf('audio_transcription', 'audio_transcription.interview')).toBe('transcript');
		expect(askOf('analysis', 'analysis.video_description')).toBe('description');
		expect(askOf('analysis', 'user-1234')).toBe('summary');
		expect(askOf('quick_decision', null)).toBe('quick_decision');
	});

	it('names each choice in English and French', () => {
		for (const { ask } of YOUTUBE_ASKS) {
			for (const messages of [en, fr]) {
				expect(messages.newJob.videoAsk[ask]).toBeTruthy();
				expect(messages.newJob.videoAsk[`${ask}Hint`]).toBeTruthy();
				expect(messages.pipeline.youtubeAnswer[ask]).toBeTruthy();
			}
		}
		expect(en.task.youtube).toBe('Read a YouTube video');
		expect(fr.task.youtube).toBe('Lire une vidéo YouTube');
	});
});

describe('tables of contents and corrections', () => {
	it('asks for the language of the answers where the model writes them', () => {
		expect(rule('analysis').answers_in_language).toBe(true);
		expect(rule('contents').answers_in_language).toBe(true);
		expect(rule('text_correction').answers_in_language).toBe(false);
		expect(rule('text_extraction').answers_in_language).toBe(false);
		// A translation answers in the language chosen, which must be chosen.
		expect(rule('translation').answers_in_language).toBe(true);
		expect(rule('translation').needs_language).toBe(true);
		expect(rule('analysis').needs_language).toBe(false);
		expect(rule('translation').line_breaks).toBe(false);
	});

	it('takes the files each task reads', () => {
		expect(readsKind(rules, 'contents', 'image')).toBe(true);
		expect(readsKind(rules, 'contents', 'text')).toBe(false);
		expect(readsKind(rules, 'text_correction', 'text')).toBe(true);
		expect(readsKind(rules, 'text_correction', 'image')).toBe(false);
		expect(taskOf('text_correction')).toBe('text_correction');
		expect(readsKind(rules, 'translation', 'text')).toBe(true);
		expect(readsKind(rules, 'translation', 'pdf')).toBe(true);
		expect(readsKind(rules, 'translation', 'image')).toBe(false);
	});
});

describe('the works publications cite (#664)', () => {
	const prompt = (id: string, part?: 'title') =>
		({
			id,
			task: 'analysis',
			schema: {
				fields: [
					{
						key: 'rows',
						label: 'Rows',
						instructions: '',
						reason: false,
						kind: {
							type: 'entries',
							fields: [
								{
									key: 'title',
									label: 'Title',
									instructions: '',
									reason: false,
									kind: { type: 'text' },
									part
								}
							]
						}
					}
				]
			}
		}) as Preset;
	const listed = [prompt('register'), prompt('references', 'title'), prompt('mine', 'title')];
	const asked = (...ids: (string | null)[]) =>
		({ setups: ids.map((id) => sampleRequest('gemini', 'gemini-helium', id)) }) as Pipeline;

	it('are an analysis to the engine, asked with the prompts that read a bibliography', () => {
		expect(taskOf('references')).toBe('analysis');
		expect(promptsOf('references', listed).map((p) => p.id)).toEqual(['references', 'mine']);
		expect(promptsOf('analysis', listed)).toEqual(listed);
	});

	it('are read in what an analysis reads', () => {
		for (const kind of ['pdf', 'image', 'text'] satisfies InputKind[]) {
			expect(readsKind(rules, 'references', kind), kind).toBe(true);
		}
		expect(readsKind(rules, 'references', 'audio')).toBe(false);
		expect(readsKind(rules, 'references', 'youtube')).toBe(false);
	});

	it('open as they were started from a pipeline all of whose prompts read them', () => {
		expect(readsReferences(asked('references', 'mine'), listed)).toBe(true);
		expect(readsReferences(asked('references', 'register'), listed)).toBe(false);
		expect(readsReferences(asked(null), listed)).toBe(false);
		expect(readsReferences(asked(), listed)).toBe(false);
	});
});

describe('the New job form as a pipeline', () => {
	const settings = {
		languageMode: 'explicit' as const,
		languages: ['fr', 'mos'],
		languagesTaken: true,
		sample: true,
		samplePages: 3,
		paged: true,
		lineBreaks: 'as_on_page' as const,
		linesTaken: true,
		pace: 'economy' as const,
		pagesPerCall: undefined
	};

	it('sends pages together only where the task can and when asked', () => {
		const extraction = rule('text_extraction');
		expect(pagesPerCallOf(extraction, 'one', 4)).toBeUndefined();
		expect(pagesPerCallOf(extraction, 'several', 1.4)).toEqual({ kind: 'several', pages: 2 });
		expect(pagesPerCallOf(extraction, 'whole', 4)).toEqual({ kind: 'whole' });
		expect(pagesPerCallOf(rule('analysis'), 'whole', 4)).toBeUndefined();
		expect(togetherOf(undefined)).toEqual({ together: 'one' });
		expect(togetherOf({ kind: 'several', pages: 6 })).toEqual({ together: 'several', pages: 6 });
		expect(togetherOf({ kind: 'whole' })).toEqual({ together: 'whole' });
	});

	it('keeps the settings that apply, and leaves out those no model takes', () => {
		expect(jobSettings(settings)).toEqual({
			languages: { mode: 'explicit', languages: ['fr', 'mos'] },
			sample_pages: 3,
			line_breaks: 'as_on_page',
			pace: 'economy',
			pages_per_call: undefined
		});
		expect(
			jobSettings({ ...settings, languagesTaken: false, paged: false, linesTaken: false })
		).toMatchObject({ languages: { mode: 'auto' }, sample_pages: null, line_breaks: null });
	});

	it('saves the form as a pipeline, and runs only the formats offered by Rust', () => {
		const req = sampleRequest('gemini', 'gemini-helium', 'p');
		const form = {
			name: 'Bulletins',
			task: 'text_extraction' as const,
			setups: [req],
			settings: jobSettings(settings),
			formats: ['txt', 'alto'] as const satisfies string[],
			offeredFormats: ['txt', 'markdown', 'docx', 'json'] as const satisfies string[],
			destination: { kind: 'beside_sources' as const }
		};
		const saved = formPipeline({
			...form,
			formats: [...form.formats],
			offeredFormats: [...form.offeredFormats]
		});
		expect(saved).toMatchObject({ id: '', name: 'Bulletins', formats: ['txt', 'alto'] });
		expect(saved.setups).toEqual([req]);
		// Applied again, the pipeline gives the same models and prompt.
		expect(draftsOf(saved)).toMatchObject([
			{
				provider: req.provider,
				model: req.model,
				presetId: 'p',
				label: '',
				mergeProvider: req.provider,
				mergeModel: req.model
			}
		]);
		const run = formPipeline(
			{ ...form, formats: [...form.formats], offeredFormats: [...form.offeredFormats] },
			true
		);
		expect(run.formats).toEqual(['txt']);
	});

	it('follows a reading with an analysis in the researcher’s usual formats', () => {
		const req = sampleRequest('gemini', 'gemini-helium', null);
		const preset = { id: 'analysis.people', name: 'People' } as Preset;
		const then = followingAnalysis(preset, req, rule('analysis'), ['markdown', 'txt'], 'fast', {
			kind: 'beside_sources'
		});
		expect(then).toMatchObject({ name: 'People', task: 'analysis' });
		expect(then.setups[0]).toMatchObject({ preset_id: 'analysis.people', label: null });
		expect(then.formats.every((f) => ['markdown', 'txt'].includes(f))).toBe(true);
		const none = followingAnalysis(preset, then.setups[0], rule('analysis'), [], 'fast', {
			kind: 'beside_sources'
		});
		expect(none.formats).toEqual(rule('analysis').formats.slice(0, 1));
	});
});

describe('the New job form kept between visits', () => {
	const form: NewJobForm = {
		mode: 'analysis',
		files: [],
		frozen: false,
		project: undefined,
		languageMode: 'auto',
		languages: [],
		lineBreaks: 'running_text',
		pace: 'fast',
		drafts: [],
		sample: false,
		samplePages: 3,
		together: 'one',
		togetherPages: 4,
		formats: ['markdown'],
		destination: { kind: 'beside_sources' },
		name: 'Letters',
		suggested: '',
		thenPreset: null,
		thenCheck: true
	};

	it('comes back when New job opens plainly, until forgotten', () => {
		keepForm(form);
		expect(formToOpen({})).toBe(form);
		expect(formToOpen({})).toBe(form);
		forgetForm();
		expect(formToOpen({})).toBeNull();
	});

	it('gives way to anything new to start from, and does not come back after it', () => {
		for (const opening of [
			{ task: 'analysis' as const },
			{ paths: ['a.pdf'] },
			{ sources: [] },
			{ project: { id: 'p', name: 'Project' } }
		]) {
			keepForm(form);
			expect(formToOpen(opening)).toBeNull();
			expect(formToOpen({})).toBeNull();
		}
	});
});

describe('the files each task’s picker offers', () => {
	const PAGES = ['pdf', 'png', 'jpg', 'jpeg', 'tif', 'tiff', 'webp', 'bmp', 'heic', 'heif'];
	const TEXT = ['txt', 'md', 'docx', 'odt', 'rtf', 'epub', 'html', 'htm', 'csv'];

	it('offers the extensions of each kind of source the task reads, as Rust lists them', () => {
		expect(taskExtensions('text_extraction')).toEqual(PAGES);
		expect(taskExtensions('contents')).toEqual(PAGES);
		expect(taskExtensions('text_correction')).toEqual([...TEXT, 'pdf']);
		expect(taskExtensions('translation')).toEqual([...TEXT, 'pdf']);
		expect(taskExtensions('analysis')).toEqual([...TEXT, ...PAGES]);
		const recordings = taskExtensions('audio_transcription');
		for (const ext of ['mp3', 'aiff', 'aif', 'wma', 'mp4', 'webm', 'wmv', 'm4v']) {
			expect(recordings).toContain(ext);
		}
		expect(recordings).not.toContain('pdf');
	});

	it('agrees with the kinds the engine’s rules say each task reads', () => {
		for (const r of rules) {
			const offered = taskExtensions(r.task);
			expect(offered.length > 0).toBe(true);
			if (!r.sources.includes('text')) expect(offered).not.toContain('txt');
			if (!r.sources.includes('pdf')) expect(offered).not.toContain('pdf');
			if (!r.sources.includes('audio')) expect(offered).not.toContain('mp3');
		}
	});

	it('never offers a spreadsheet, which no task reads', () => {
		expect(documentExtensions()).not.toContain('xlsx');
	});

	it('names no spreadsheet among the files Kalamu reads, in every language', () => {
		for (const m of [en, fr]) expect(m.newJob.setAside.kinds).not.toMatch(/Excel|xlsx/i);
	});

	it('offers a project every file some task reads, once each', () => {
		const all = documentExtensions();
		expect(new Set(all).size).toBe(all.length);
		for (const ext of [...PAGES, ...TEXT, 'mp3', 'mov']) expect(all).toContain(ext);
	});

	it('names the formats that need a model reporting layout, from Rust', () => {
		expect(LAYOUT_FORMATS).toEqual(['searchable_pdf', 'alto', 'page_xml']);
		expect(TIMED_FORMATS).toEqual(['srt', 'vtt']);
	});

	it('says which chosen sources get a searchable PDF: the PDFs only, as the engine writes it', () => {
		expect(PDF_FORMATS).toEqual(['searchable_pdf']);
		const of = (...kinds: SourceFile['kind'][]) => kinds.map((kind) => ({ kind }) as SourceFile);
		expect(pdfReach(of())).toBe('all');
		expect(pdfReach(of('pdf', 'pdf'))).toBe('all');
		expect(pdfReach(of('pdf', 'image'))).toBe('some');
		expect(pdfReach(of('image'))).toBe('none');
	});

	it('reaches placed PDFs for searchable PDF on text correction (#262)', () => {
		const placedPdf = {
			file_name: 'letter.txt',
			kind: 'text',
			derived_from: {
				placed: true,
				has_pages: true,
				original_path: '/scans/letter.pdf'
			}
		} as SourceFile;
		const placedImage = {
			file_name: 'page1.txt',
			kind: 'text',
			derived_from: {
				placed: true,
				has_pages: true,
				original_path: '/scans/page1.png'
			}
		} as SourceFile;
		expect(pdfReach([placedPdf])).toBe('all');
		expect(pdfReach([placedImage])).toBe('none');
		expect(pdfReach([placedPdf, placedImage])).toBe('some');
	});
});
