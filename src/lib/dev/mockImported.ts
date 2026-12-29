// Transcripts imported from subtitle files (#674), for the pretend back end: an interview (SRT)
// with its recording beside it, a market's (WebVTT) beside a recording too short to be its own,
// and a radio programme whose times cannot be read. The picker gives the interview;
// `?subtitles=all` gives the three. The job the import makes keeps the corrections made to it and
// the recording it is paired with; `?view=review-imported` and `?view=jobs-imported` open on one
// imported earlier, paired with nothing (`&paired`: with its recording). Development builds only.

import type { CaptionsImport } from '../bindings/CaptionsImport.js';
import type { CaptionsLook } from '../bindings/CaptionsLook.js';
import type { CaptionsPreview } from '../bindings/CaptionsPreview.js';
import type { Correction } from '../bindings/Correction.js';
import type { Cue } from '../bindings/Cue.js';
import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { RecordingLook } from '../bindings/RecordingLook.js';
import type { Segment } from '../bindings/Segment.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import { audioJob, recording as sampleRecording } from './mockJobs.js';
import { progressOf } from './mockLarge.js';
import { say } from './mockNames.js';

declare global {
	interface Window {
		/** What the import was asked for, last. */
		__kalamuImported?: CaptionsImport;
	}
}

const FOLDER = 'C:\\Archives\\Entretiens\\';
export const INTERVIEW = `${FOLDER}imam-bobo-2024-03-14.srt`;
export const MARKET = `${FOLDER}marche-koudougou.vtt`;
export const RADIO = `${FOLDER}radio-1998.srt`;
/** The recordings beside the first two, and how long each lasts. */
const BESIDE: Record<string, [string, number]> = {
	[INTERVIEW]: [`${FOLDER}imam-bobo-2024-03-14.mp3`, 71_000],
	[MARKET]: [`${FOLDER}marche-koudougou.mp4`, 21_000]
};

/** Each cue's times, in seconds, then its words. */
const INTERVIEW_CUES: [number, number, string][] = [
	[0.4, 4.2, 'Enquêtrice: Bonjour, merci de nous recevoir.\nPouvez-vous vous présenter ?'],
	[4.6, 9.8, 'Imam: Je suis l’imam de la mosquée de Dioulassoba depuis 1998.'],
	[10.2, 14.9, 'Imam: Mon père l’était avant moi, et son père avant lui.'],
	[16.1, 19.5, 'Enquêtrice: Comment la communauté a-t-elle changé ?'],
	[
		20.0,
		26.7,
		'Imam: Beaucoup de jeunes sont venus de Koudougou\net de Ouagadougou pour étudier ici.'
	],
	[27.3, 33.1, 'Imam: Nous avons ouvert une médersa en 2004, avec l’aide des familles.'],
	[34.0, 38.4, 'Note: le micro est déplacé, quelques mots manquent.'],
	[39.2, 45.8, 'Imam: An ye misiri kura jɔ san fila kɔnɔ.'],
	[46.5, 52.0, 'Enquêtrice: Une nouvelle mosquée, en deux ans ?'],
	[52.4, 58.9, 'Imam: Oui. Chacun a donné ce qu’il pouvait.']
];
const MARKET_CUES: [number, number, string, string][] = [
	[1.0, 4.0, 'Awa', 'Le mil est passé de 15 à 22 francs.'],
	[4.0, 7.5, 'Salif', 'Et le transport a doublé depuis les pluies.'],
	[7.2, 11.0, 'Awa', 'On ne peut plus vendre au même prix.'],
	[34.0, 38.0, 'Salif', 'La piste est coupée à Gorom-Gorom.']
];

/** A cue's words, without the name before them when it is one of `speakers`. */
function cue(at: number, [from, to, words]: [number, number, string], speakers: string[]): Cue {
	const name = speakers.find((s) => words.startsWith(`${s}: `));
	return {
		number: at + 1,
		id: String(at + 1),
		start_ms: from * 1_000,
		end_ms: to * 1_000,
		...(name ? { speaker: name } : {}),
		text: name ? words.slice(name.length + 2) : words,
		line: at * 4 + 1
	};
}

function cuesOf(path: string, speakers: string[]): Cue[] {
	if (path === MARKET) {
		return MARKET_CUES.map(([from, to, speaker, text], at) => ({
			number: at + 1,
			start_ms: from * 1_000,
			end_ms: to * 1_000,
			speaker,
			text,
			line: at * 3 + 5
		}));
	}
	return INTERVIEW_CUES.map((c, at) => cue(at, c, speakers));
}

const NAMES = ['Enquêtrice', 'Imam', 'Note'];
const nameOf = (path: string) => path.split('\\').pop() ?? path;

function preview(path: string): CaptionsPreview {
	const cues = cuesOf(path, NAMES);
	const count = (name: string) => cues.filter((c) => c.speaker === name).length;
	const found = (names: string[]) => names.map((name) => ({ name, cues: count(name) }));
	const at = (i: number) => ({ number: i + 1, line: cues[i].line, start_ms: cues[i].start_ms });
	const market = path === MARKET;
	return {
		format: market ? 'vtt' : 'srt',
		read_as: 'utf8',
		...(market ? { language: 'fr' } : {}),
		cues: cues.length,
		first: cues.slice(0, 3),
		last: cues.slice(Math.max(3, cues.length - 3)),
		start_ms: cues[0].start_ms,
		end_ms: cues[cues.length - 1].end_ms,
		voices: market ? found(['Awa', 'Salif']) : [],
		names: market ? [] : found(NAMES),
		notes: market
			? [
					{ about: 'overlap', count: 1, first: [at(2)] },
					{ about: 'comments', count: 2, first: [] }
				]
			: []
	};
}

/** A recording for subtitles whose last ends at `ends`. */
function recordingAt(path: string, ends: number): RecordingLook {
	const lasts = Object.values(BESIDE).find(([p]) => p === path)?.[1] ?? 71_000;
	return {
		path,
		file_name: nameOf(path),
		duration_ms: lasts,
		...(lasts + 5_000 < ends
			? { doubt: { kind: 'ends_before', recording_ms: lasts, subtitles_ms: ends } }
			: {})
	};
}

function look(path: string): CaptionsLook {
	const told = { path, file_name: nameOf(path) };
	if (path === RADIO) {
		return {
			...told,
			found: {
				kind: 'refused',
				faults: [
					{ kind: 'times', number: 12, line: 46, found: '00:01:2l,000 --> 00:01:24,500' },
					{ kind: 'ends_before', number: 31, line: 122, found: '00:04:10,000 --> 00:04:01,000' }
				],
				count: 2
			}
		};
	}
	const read = preview(path);
	const beside = BESIDE[path];
	return {
		...told,
		found: { kind: 'subtitles', preview: read },
		...(beside ? { recording: recordingAt(beside[0], read.end_ms) } : {})
	};
}

/** A job imported, its transcripts' cues as they now read, and what the corrections kept. */
interface Imported {
	job: Job;
	pieces: PieceView[];
}
let made: Imported | null = null;

const text = (cues: Segment[]) =>
	cues.map((c) => (c.speaker ? `${c.speaker}: ${c.text}` : c.text)).join('\n\n');

function sourceOf(file: CaptionsImport['files'][number], at: number): SourceFile {
	const read = preview(file.path);
	const recording = file.recording ? recordingAt(file.recording, read.end_ms) : null;
	return {
		...sampleRecording,
		id: `00000000-0000-0000-0000-0000000000e${at + 1}`,
		path: file.path,
		file_name: nameOf(file.path),
		sha256: `e${at}`.repeat(32),
		size_bytes: 1_400,
		kind: 'captions',
		duration_ms: null,
		imported: {
			captions: {
				format: read.format,
				imported_at: Date.parse('2026-12-28T09:30:00Z'),
				cues: read.cues,
				start_ms: read.start_ms,
				end_ms: read.end_ms,
				...(file.speakers?.length ? { names_read_as_speakers: file.speakers } : {})
			},
			...(recording ? { recording: { ...sampleRecording, ...recording } } : {})
		}
	};
}

export const IMPORTED_JOB = '00000000-0000-0000-0000-0000000000ji';
const SETUP = '00000000-0000-0000-0000-0000000000e0';

function make(asked: CaptionsImport): Imported {
	const sources = asked.files.map(sourceOf);
	const languages = asked.languages ?? { mode: 'auto' as const };
	const job: Job = {
		...audioJob,
		id: IMPORTED_JOB,
		name: asked.name.trim() || sources[0].file_name.replace(/\.(srt|vtt)$/, ''),
		sources,
		setups: [
			{
				...audioJob.setups[0],
				id: SETUP,
				label: 'imported',
				provider: '',
				model: '',
				prompt: {
					preset_id: '',
					preset_name: '',
					template: '',
					text: '',
					user_prompt: ''
				},
				options: { temperature: null, diarize: false, timestamps: false, speakers: null }
			}
		],
		settings: { ...audioJob.settings, languages },
		status: 'completed'
	};
	const pieces = sources.map((source, i): PieceView => {
		const file = asked.files[i];
		const segments = cuesOf(file.path, file.speakers ?? []).map(
			({ number, id, start_ms, end_ms, speaker, text }) => ({
				start_ms,
				end_ms,
				speaker: speaker ?? null,
				text,
				cue: { number, ...(id ? { id } : {}) }
			})
		);
		return {
			setup_id: SETUP,
			source_id: source.id,
			index: 0,
			piece: { kind: 'segment', index: 0, start_ms: 0, end_ms: preview(file.path).end_ms },
			status: 'done',
			error: null,
			ai_text: text(segments),
			corrected_text: null,
			reviewed: false,
			model_version: null,
			cost_usd: null,
			segments,
			ai_fields: [],
			corrected_fields: null,
			speakers: [...new Set(segments.flatMap((s) => (s.speaker ? [s.speaker] : [])))],
			speaker_names: {},
			source_text: null,
			truncated: false
		};
	});
	return { job, pieces };
}

/** The view asked by the address: an interview imported earlier. */
const viewed = () =>
	typeof location !== 'undefined' &&
	/imported/.test(new URLSearchParams(location.search).get('view') ?? '');

function imported(): Imported | null {
	if (!made && viewed()) {
		const [recording] = BESIDE[INTERVIEW];
		const paired = new URLSearchParams(location.search).has('paired');
		made = make({
			name: say('Interview in Bobo-Dioulasso', 'Entretien à Bobo-Dioulasso'),
			files: [
				{
					path: INTERVIEW,
					speakers: ['Enquêtrice', 'Imam'],
					...(paired ? { recording } : {})
				}
			],
			languages: { mode: 'explicit', languages: ['fr', 'dyu'] }
		});
	}
	return made;
}

/** The transcript the preview opens on, by its source. */
export const IMPORTED_SOURCE = sourceOf({ path: INTERVIEW }, 0).id;

export function importedListed(like: JobSummary | undefined): JobSummary[] {
	const held = imported();
	if (!like || !held) return [];
	return [
		{
			...like,
			id: IMPORTED_JOB,
			name: held.job.name,
			task: 'audio_transcription',
			status: 'completed',
			imported: true,
			source_count: held.job.sources.length,
			setup_count: 1,
			pieces_total: held.pieces.length,
			pieces_finished: held.pieces.length,
			pieces_failed: 0,
			pieces_truncated: 0,
			models: [],
			cost_usd: null,
			workflow: null
		}
	];
}

/** A correction kept: as long as it has a paragraph for each subtitle, each has its words and
 * keeps its times. */
function saved(held: Imported, c: Correction): unknown {
	const piece = held.pieces.find((p) => p.source_id === c.source_id && p.index === c.index);
	if (!piece) return undefined;
	piece.corrected_text = c.text;
	piece.reviewed = c.reviewed;
	const file = held.job.sources.find((s) => s.id === c.source_id);
	const names = file?.imported?.captions.names_read_as_speakers ?? [];
	const read = cuesOf(file?.path ?? INTERVIEW, names);
	const paragraphs = (c.text ?? piece.ai_text ?? '').split(/\n{2,}/);
	const lost = paragraphs.length !== read.length;
	piece.times_lost = lost
		? { kind: 'paragraphs', paragraphs: paragraphs.length, lines: read.length }
		: undefined;
	piece.segments = read.map(({ number, id, start_ms, end_ms, speaker, text }, i) => {
		const now = /^([^:\n]{1,40}): ([\s\S]*)$/.exec(lost ? '' : paragraphs[i]);
		return {
			start_ms,
			end_ms,
			speaker: now ? now[1] : (speaker ?? null),
			text: lost ? text : now ? now[2] : paragraphs[i],
			cue: { number, ...(id ? { id } : {}) }
		};
	});
	return {
		setup_id: c.setup_id,
		source_id: c.source_id,
		index: c.index,
		corrected_text: c.text,
		corrected_fields: null,
		reviewed: c.reviewed,
		segments: structuredClone(piece.segments),
		times_lost: piece.times_lost
	};
}

/** The recordings a job's transcripts are paired with. */
const pairedIn = (job: Job) =>
	job.sources.flatMap((s) => {
		const recording = s.imported?.recording;
		if (!recording) return [];
		return [
			{ source_id: s.id, recording: recordingAt(recording.path, s.imported!.captions.end_ms) }
		];
	});

/** Files dropped or picked: subtitle files apart from those a task reads. */
export const isSubtitles = (path: string) => /\.(srt|vtt)$/i.test(path);

/** What the pickers of subtitles and of one recording give; undefined for any other. */
function picked(a: Record<string, unknown>): unknown {
	const { filters = [], multiple } = (a.options ?? {}) as {
		filters?: { extensions: string[] }[];
		multiple?: boolean;
	};
	const offers = (extension: string) => filters.some((f) => f.extensions.includes(extension));
	const query = new URLSearchParams(location.search);
	if (offers('srt')) {
		return query.get('subtitles') === 'all' ? [INTERVIEW, MARKET, RADIO] : [INTERVIEW];
	}
	if (offers('mp3') && multiple === false) {
		return query.has('other-recording') ? BESIDE[MARKET][0] : BESIDE[INTERVIEW][0];
	}
	return undefined;
}

/** Answers for the import and for the job it made; undefined for any other. */
export function importedCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'plugin:dialog|open':
			return picked(a);
		case 'look_at_captions':
			return (a.paths as string[]).map(look);
		case 'look_at_recording':
			return recordingAt(String(a.path), Number(a.subtitlesMs));
		case 'import_captions':
			window.__kalamuImported = a.import as CaptionsImport;
			made = make(window.__kalamuImported);
			return made.job;
	}
	const correction = a.correction as Correction | undefined;
	const held = imported();
	if (!held) return cmd === 'paired_recordings' ? [] : undefined;
	if ((a.jobId ?? a.id ?? correction?.job_id) !== IMPORTED_JOB) {
		return cmd === 'paired_recordings' ? [] : undefined;
	}
	switch (cmd) {
		case 'get_job':
			return held.job;
		case 'rename_job':
			held.job.name = String(a.name).trim() || held.job.name;
			return null;
		case 'source_pieces':
			return structuredClone(held.pieces.filter((p) => p.source_id === a.sourceId));
		case 'job_scores':
			return { total: [], sources: [] };
		case 'compare_source':
			return { scores: [], pages: [], whole: [] };
		case 'job_progress':
			return progressOf(held.pieces, a.sources as string[]);
		case 'job_outputs':
			return { files: [], unplaced: null };
		case 'export_job_to':
			window.__kalamuJobExported = {
				jobId: IMPORTED_JOB,
				format: String(a.format),
				folder: String(a.folder),
				replace: a.replace === true
			};
			return {
				files: held.job.sources.map((s) => `${a.folder}\\${s.file_name}.${a.format}`),
				there: []
			};
		case 'save_correction':
			return saved(held, correction!);
		case 'paired_recordings':
			return pairedIn(held.job);
		case 'pair_recording': {
			const source = held.job.sources.find((s) => s.id === a.sourceId);
			if (!source?.imported) return null;
			const recording = a.recording
				? recordingAt(String(a.recording), source.imported.captions.end_ms)
				: null;
			source.imported.recording = recording ? { ...sampleRecording, ...recording } : undefined;
			return recording;
		}
		default:
			return undefined;
	}
}
