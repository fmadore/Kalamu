// The sample jobs the development mock answers with: a newspaper read by two set-ups, a
// recording cut short by a quit, a paused job, a YouTube video and an analysis.

import type { Correction } from '../bindings/Correction.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { Job } from '../bindings/Job.js';
import type { JobAgreement } from '../bindings/JobAgreement.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { ListedAdded } from '../bindings/ListedAdded.js';
import type { PieceView } from '../bindings/PieceView.js';
import { LETTERS_OTHERWISE, LETTERS_PAGE, otherLettersOf, withLetters } from './mockLetters.js';
import { SEQUEL, SEQUEL_PAGE, withSequel } from './mockMerged.js';
import { BULLETIN_TITLE, WORKFLOW_NAME, say } from './mockNames.js';
import { TABLE_OTHERWISE, TABLE_PAGE, withTable } from './mockTable.js';

/** What the sample settings export with, which the sample jobs carry. */
export const EXPORT_OPTIONS = { piece_markers: true, speaker_labels: true, timestamps: true };

export const source = {
	id: '00000000-0000-0000-0000-000000000001',
	path: 'C:\\Archives\\Bulletin\\bulletin-1957-05.pdf',
	file_name: 'bulletin-1957-05.pdf',
	sha256: 'ab'.repeat(32),
	size_bytes: 4_200_000,
	kind: 'pdf' as const,
	page_count: 3,
	duration_ms: null,
	split_spreads: false,
	even_out_volume: false
};

/** The bulletin's second sheet, a file of the same job under `?merged`. */
export const sequel = {
	...source,
	id: '00000000-0000-0000-0000-000000000021',
	path: `C:\\Archives\\Bulletin\\${SEQUEL}`,
	file_name: SEQUEL,
	sha256: 'cd'.repeat(32),
	page_count: 1
};

/** `?handwritten`: the bulletin's first set-up read it as handwriting, for the prompt a passage's
 * correction starts from. */
const handwritten =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('handwritten');

/** `?arabic`: the bulletin's first page ends with a paragraph in Arabic, and the interview with a
 * turn in it, to see each paragraph read in its own direction beside the French. */
const arabic =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('arabic');
/** The paragraph and the turn in Arabic, under `?arabic`. */
export const ARABIC_PARAGRAPH =
	'اجتمع المصلون في مسجد باماكو بعد صلاة الجمعة، واختاروا لجنة لجمع التبرعات من أجل ترميم المئذنة.';
export const ARABIC_TURN = 'نعم، نصلي الجمعة في المسجد الكبير منذ سنوات طويلة.';

export const setupA = {
	id: '00000000-0000-0000-0000-00000000000a',
	label: 'gemini-3.8-flash',
	provider: 'gemini',
	model: 'gemini-3.8-flash',
	prompt: {
		preset_id: handwritten ? 'text_extraction.handwritten' : 'text_extraction.newspaper',
		preset_name: handwritten ? 'Handwritten document or manuscript' : 'Newspaper',
		template: '',
		text: '',
		user_prompt: ''
	},
	options: { temperature: null, diarize: false, timestamps: false, speakers: null }
};
export const setupB = {
	...setupA,
	id: '00000000-0000-0000-0000-00000000000b',
	label: 'claude-opus-5-5',
	provider: 'anthropic',
	model: 'claude-opus-5-5'
};

export const job: Job = {
	id: '00000000-0000-0000-0000-0000000000j1',
	name: BULLETIN_TITLE,
	task: 'text_extraction',
	created_at: Date.now() - 3_600_000,
	sources: withSequel ? [source, sequel] : [source],
	setups: [setupA, setupB],
	settings: {
		languages: { mode: 'explicit', languages: ['fr'] },
		sample_pages: null,
		line_breaks: 'running_text',
		pace: 'fast'
	},
	output: {
		formats: ['txt', 'docx'],
		destination: { kind: 'beside_sources' },
		options: EXPORT_OPTIONS
	},
	status: 'completed'
};

export const summaries: JobSummary[] = [
	{
		id: job.id,
		name: job.name,
		task: 'text_extraction',
		status: 'completed',
		created_at: job.created_at,
		updated_at: Date.now(),
		source_count: job.sources.length,
		setup_count: 2,
		pieces_total: withSequel ? 8 : 6,
		pieces_finished: withSequel ? 8 : 6,
		pieces_failed: 0,
		pieces_truncated: 1,
		cost_usd: 0.0162,
		models: ['gemini-3.8-flash'],
		workflow: WORKFLOW_NAME,
		ceiling_usd: null
	},
	{
		id: '00000000-0000-0000-0000-0000000000j2',
		name: 'Entretiens Ouagadougou',
		task: 'audio_transcription',
		status: 'interrupted',
		created_at: Date.now() - 86_400_000,
		updated_at: Date.now() - 80_000_000,
		source_count: 4,
		setup_count: 1,
		pieces_total: 4,
		pieces_finished: 2,
		pieces_failed: 0,
		pieces_truncated: 0,
		cost_usd: 0.02,
		models: ['voxtral-mini-transcribe-2'],
		workflow: null,
		ceiling_usd: null
	},
	// Paused by the researcher half an hour ago: with the interview cut short by a quit, two jobs
	// for the sidebar's foot to offer to resume.
	{
		id: '00000000-0000-0000-0000-0000000000j8',
		name: 'Rapports de cercle, Dori',
		task: 'text_extraction',
		status: 'paused',
		created_at: Date.now() - 7_200_000,
		updated_at: Date.now() - 1_800_000,
		source_count: 3,
		setup_count: 1,
		pieces_total: 12,
		pieces_finished: 5,
		pieces_failed: 0,
		pieces_truncated: 0,
		cost_usd: 0.006,
		models: ['gemini-3.8-flash'],
		workflow: null,
		// Stops at 40 cents (#281): its page says so under what it has spent, until it is reached.
		ceiling_usd: 0.4,
		// `?held=ceiling`, `?held=month`, `?held=batches` (the month's, with other jobs' batches)
		// or `?held=estimate`: paused by Kalamu about spending (#281).
		...heldForSpending()
	}
];

function heldForSpending(): Pick<JobSummary, 'hold'> {
	// Read in the browser only: the specs import these jobs in Node too.
	if (typeof location === 'undefined') return {};
	const held = new URLSearchParams(location.search).get('held');
	if (held === 'ceiling') return { hold: { kind: 'ceiling', limit_usd: 0.4, spent_usd: 0.42 } };
	if (held === 'month') return { hold: { kind: 'month', limit_usd: 20, spent_usd: 20.35 } };
	if (held === 'batches')
		return { hold: { kind: 'month', limit_usd: 20, spent_usd: 12.5, batches_usd: 7.8 } };
	if (held === 'estimate')
		return { hold: { kind: 'past_estimate', estimate_usd: 0.002, spent_usd: 0.006 } };
	return {};
}

/** Older finished jobs, enough for the sidebar to list only the most recent and link to the
 *  Jobs page; each with the names of its files, for the page's search. One read YouTube videos. */
const ARCHIVE: [string, JobSummary['task'], string, 'youtube'?][] = [
	['Fonds Cissé, carton 3', 'text_extraction', 'cisse-carton3'],
	['Prêches du vendredi, Bobo-Dioulasso', 'audio_transcription', 'preche'],
	['Journal officiel AOF, 1946', 'text_extraction', 'jo-aof-1946'],
	['Entretien avec El Hadj Moussa', 'audio_transcription', 'moussa'],
	['Correspondance du cercle de Kankan', 'text_extraction', 'kankan'],
	['Revue Islam et Société, nº 12', 'contents', 'islam-societe-12'],
	['Conférences Ramadan 2023', 'audio_transcription', 'ramadan-2023', 'youtube'],
	['Rapports politiques, Niamey, 1952', 'text_extraction', 'niamey-1952'],
	['Personnes et lieux, bulletins', 'analysis', 'bulletins'],
	['Manuscrits ajami, lot 2', 'text_extraction', 'ajami-lot2'],
	['Radio Al Houda, émissions', 'audio_transcription', 'al-houda'],
	['Le Réveil, 1950–1951', 'contents', 'reveil'],
	['Notes de terrain, Korhogo', 'text_extraction', 'korhogo'],
	['Fatwas, recueil Diallo', 'text_correction', 'diallo-fatwas'],
	['Archives de la mission, Lomé', 'text_extraction', 'lome-mission'],
	['Entretiens Cotonou, série B', 'audio_transcription', 'cotonou-b'],
	['Ton des articles, 1957', 'analysis', 'ton-1957'],
	['Tracts électoraux, 1958', 'text_extraction', 'tracts-1958'],
	['Sermons du Maouloud', 'audio_transcription', 'maouloud'],
	['Registres scolaires, médersa', 'text_extraction', 'medersa'],
	['Témoignages de pèlerins', 'audio_transcription', 'pelerins'],
	['Bulletin Afrique-Information', 'text_extraction', 'afrique-info'],
	['Circulaires du gouverneur', 'text_extraction', 'circulaires'],
	['Lettres de Cerno Bokar', 'text_extraction', 'cerno-bokar']
];

export const archiveJobs: (JobSummary & { files: string[] })[] = ARCHIVE.map(
	([name, task, stem, youtube], i) => {
		const sources = 1 + ((i * 7) % 5);
		const pieces = sources * (2 + (i % 4));
		const failed = i % 9 === 4 ? 2 : 0;
		const ext = task === 'audio_transcription' ? (i % 2 ? 'mp4' : 'm4a') : 'pdf';
		const recording = task === 'audio_transcription' && !youtube;
		return {
			id: `00000000-0000-0000-0000-0000000a${String(i).padStart(4, '0')}`,
			name,
			task,
			status: failed > 0 ? 'completed_with_errors' : i === 15 ? 'cancelled' : 'completed',
			created_at: Date.now() - (2 + i * 3) * 86_400_000,
			updated_at: Date.now() - (2 + i * 3) * 86_400_000 + 3_600_000,
			source_count: sources,
			setup_count: 1,
			pieces_total: pieces,
			pieces_finished: pieces - failed,
			pieces_failed: failed,
			pieces_truncated: 0,
			cost_usd: task === 'text_correction' ? null : 0.004 * pieces,
			models: [recording ? 'voxtral-mini-transcribe-2' : 'gemini-3.8-flash'],
			workflow: null,
			ceiling_usd: null,
			...(youtube ? { youtube: true } : {}),
			files: Array.from({ length: sources }, (_, n) => `${stem}-${n + 1}.${ext}`)
		};
	}
);

export const texts = [
	withTable
		? TABLE_PAGE
		: "Réception au Gouvernement général\nDakar, le 3 mai 1957\n\nLe Gouverneur général a reçu ce matin les délégués de la Mission catholique et de l'Union culturelle musulmane. L'entretien, qui s'est prolongé plus d'une heure, a porté sur l'enseignement dans les écoles de brousse et sur l'organisation du prochain pèlerinage.\nLes délégués ont remis au Gouverneur un mémoire signé par les notables de plusieurs cercles, demandant l'ouverture de classes du soir pour les adultes.\n\nUne réunion à Bamako\n\nLa réunion tenue à la mosquée de Bamako a rassemblé plus de deux cents fidèles autour de l'imam. Après la prière, l'assemblée a désigné une commission chargée de recueillir les cotisations pour la réfection du minaret.\nLe commandant de cercle assistait à la séance. Il a rappelé que les associations doivent déposer leurs statuts auprès de l'administration avant la fin du mois." +
			(arabic ? `\n\n${ARABIC_PARAGRAPH}` : ''),
	withLetters
		? LETTERS_PAGE
		: "La réunion tenue à la mosquée de Bamako a rassemblé plus de deux cents fidèles autour de l'imam.",
	'[BLANK PAGE]'
];
/** The second model's reading: three places read otherwise, and two words it left out. */
const variant = (t: string) =>
	(t === TABLE_PAGE ? TABLE_OTHERWISE : t === LETTERS_PAGE ? LETTERS_OTHERWISE : t)
		.replace('3 mai', '5 mai')
		.replace(' ce matin', '')
		.replace('deux cents', 'trois cents')
		.replace('minaret', 'marché')
		.replace('المئذنة', 'السوق');

/** Whether the second model's last page could not be cut from the file (`?failed=cut`). */
const cutFailed =
	typeof location !== 'undefined' && new URLSearchParams(location.search).get('failed') === 'cut';

/** A page not cut from its file, as the engine stores it: the English sentence, and media's id
 * with the library's own words, which the interface words in its language. */
const notCut = {
	status: 'failed' as const,
	error: 'The PDF could not be opened: invalid cross-reference table',
	reason: { id: 'media.pdf', detail: 'invalid cross-reference table' },
	ai_text: ''
};

/** The newspaper job's files, each with its pages as the first model reads them. */
const files = withSequel
	? [
			{ id: source.id, pages: texts },
			{ id: sequel.id, pages: [SEQUEL_PAGE] }
		]
	: [{ id: source.id, pages: texts }];

export const pieces: PieceView[] = [setupA, setupB].flatMap((setup, s) =>
	files.flatMap((file) =>
		file.pages.map((text, index) => ({
			setup_id: setup.id,
			source_id: file.id,
			index,
			piece: { kind: 'page' as const, number: index + 1 },
			status: 'done' as const,
			error: null,
			ai_text: s === 0 ? text : variant(text),
			corrected_text: null,
			reviewed: index === 0 && s === 0,
			model_version: `${setup.model}-001`,
			cost_usd: 0.0012,
			segments: [],
			ai_fields: [],
			corrected_fields: null,
			speakers: [],
			speaker_names: {},
			source_text: null,
			truncated: s === 0 && index === 2,
			other_letters: otherLettersOf(s === 0 ? text : variant(text), index === 0 && s === 0),
			...(cutFailed && s === 1 && index === 2 ? notCut : {})
		}))
	)
);

/** The paused job's own page: the newspaper's file, read by one set-up. */
export const pausedJob: Job = {
	...job,
	id: '00000000-0000-0000-0000-0000000000j8',
	name: 'Rapports de cercle, Dori',
	setups: [setupA],
	status: 'paused'
};

export const recording = {
	...source,
	id: '00000000-0000-0000-0000-000000000002',
	path: 'C:\\Archives\\Entretiens\\imam-2024-03.m4a',
	file_name: 'imam-2024-03.m4a',
	kind: 'audio' as const,
	page_count: null,
	duration_ms: 2_520_000
};

export const audioSetup = {
	...setupA,
	id: '00000000-0000-0000-0000-00000000000c',
	label: 'voxtral-small-transcribe-3-0',
	provider: 'mistral',
	model: 'voxtral-small-transcribe-3-0',
	options: { temperature: null, diarize: true, timestamps: true, speakers: null }
};

export const audioJob: Job = {
	...job,
	id: '00000000-0000-0000-0000-0000000000j2',
	name: 'Entretiens Ouagadougou',
	task: 'audio_transcription',
	sources: [recording],
	setups: [audioSetup],
	status: 'interrupted'
};

export const lines = [
	['Speaker 1', 'Bonjour, merci de nous recevoir. Pouvez-vous vous présenter ?'],
	['Speaker 2', "Je suis l'imam de la mosquée du quartier depuis 1998."],
	['Speaker 1', 'Comment la communauté a-t-elle changé depuis ?'],
	['Speaker 2', 'Beaucoup de jeunes sont venus de Bobo-Dioulasso et de Koudougou.'],
	['Speaker 2', "Nous avons ouvert une médersa en 2004, avec l'aide des familles."],
	...(arabic ? [['Speaker 2', ARABIC_TURN]] : [])
];
/** The names given in the preview's review, applied as the engine applies them. */
let speakerNames: Record<string, string> = {};
/** The names the researcher gave the recording's speakers. */
export function nameSpeakers(names: Record<string, string>): void {
	speakerNames = { ...names };
}
export const named = (label: string) => speakerNames[label]?.trim() || label;

/** With `?long-piece`, the recording is a three-hour interview transcribed in one piece: some
 * 2,160 turns and 28,000 words, to measure the review on the longest text a piece holds. */
const LONG_PIECE_MS = 3 * 3_600_000;
const longPiece = () =>
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('long-piece');

/** The turns of the three-hour piece, one every five seconds, the sample's lines in turn with
 * a count so no two turns read alike. */
function longTurns(): { start_ms: number; end_ms: number; speaker: string; text: string }[] {
	return Array.from({ length: LONG_PIECE_MS / 5_000 }, (_, k) => {
		const [speaker, text] = lines[k % lines.length];
		return {
			start_ms: k * 5_000,
			end_ms: (k + 1) * 5_000,
			speaker: named(speaker),
			text: `${text} (${k + 1})`
		};
	});
}

export const audioPieces = (): PieceView[] =>
	longPiece() ? [longAudioPiece()] : shortAudioPieces();

/** The three-hour piece; with `?long-piece=corrected`, corrected in one turn of ten, so its
 * corrections are marked across the whole text. */
function longAudioPiece(): PieceView {
	const turns = longTurns();
	const text = turns.map((t) => `${t.speaker}: ${t.text}`);
	const corrected = new URLSearchParams(location.search).get('long-piece') === 'corrected';
	return {
		...shortAudioPieces()[0],
		piece: { kind: 'segment' as const, index: 0, start_ms: 0, end_ms: LONG_PIECE_MS },
		ai_text: text.join('\n'),
		corrected_text: corrected
			? text.map((line, k) => (k % 10 === 0 ? line.replace(/: (\S+)/, ': $1s') : line)).join('\n')
			: null,
		segments: turns
	};
}

/** With `?silent`, the second part of the recording has three minutes without a word (#687): where
 * they begin and end, from the start of the part. */
export const SILENT =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('silent')
		? { from_ms: 62_000, to_ms: 250_000 }
		: null;

const shortAudioPieces = (): PieceView[] =>
	[0, 1].map((index) => ({
		setup_id: audioSetup.id,
		source_id: recording.id,
		index,
		piece: {
			kind: 'segment' as const,
			index,
			start_ms: index * 1_260_000,
			end_ms: (index + 1) * 1_260_000
		},
		status: 'done' as const,
		error: null,
		ai_text: lines.map(([who, text]) => `${named(who)}: ${text}`).join('\n'),
		corrected_text: null,
		reviewed: false,
		model_version: 'voxtral-small-transcribe-3-0',
		cost_usd: 0.084,
		ai_fields: [],
		corrected_fields: null,
		segments: lines.map(([speaker, text], k) => ({
			start_ms: k * 1_800,
			end_ms: (k + 1) * 1_800,
			speaker: named(speaker),
			text
		})),
		speakers: ['Speaker 1', 'Speaker 2'],
		speaker_names: { ...speakerNames },
		source_text: null,
		truncated: false,
		...(SILENT && index === 1 ? { wordless: [SILENT] } : {})
	}));

/** A YouTube video transcribed by Gemini, its times written into the text as Gemini does. */
export const video = {
	...recording,
	id: '00000000-0000-0000-0000-000000000005',
	path: 'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
	file_name: 'Conférence sur le jeûne, mosquée de Ouagadougou [dQw4w9WgXcQ]',
	title: 'Conférence sur le jeûne, mosquée de Ouagadougou',
	kind: 'youtube' as const,
	size_bytes: 0,
	duration_ms: null
};

const videoSetup = {
	...audioSetup,
	id: '00000000-0000-0000-0000-00000000000d',
	label: 'gemini-3.8-flash',
	provider: 'gemini',
	model: 'gemini-3.8-flash'
};

export const videoJob: Job = {
	...audioJob,
	id: '00000000-0000-0000-0000-0000000000j4',
	name: 'Conférence, mosquée de Ouagadougou',
	sources: [video],
	setups: [videoSetup],
	status: 'completed'
};

export const videoPieces = (): PieceView[] => [
	{
		...audioPieces()[0],
		setup_id: videoSetup.id,
		source_id: video.id,
		piece: { kind: 'whole' as const },
		model_version: 'gemini-3.8-flash-001',
		cost_usd: 0.031,
		segments: lines.map(([speaker, text], k) => ({
			start_ms: k * 95_000 + 4_000,
			end_ms: (k + 1) * 95_000 + 4_000,
			speaker: named(speaker),
			text
		}))
	}
];

/** An analysis of one article by two models, for the analysis review. */
export const article = {
	...source,
	id: '00000000-0000-0000-0000-000000000003',
	path: 'C:\\Archives\\Bulletin\\bulletin-1957-05.txt',
	file_name: 'bulletin-1957-05.txt',
	kind: 'text' as const,
	page_count: null,
	duration_ms: null
};

const analysisSchema = {
	fields: [
		{
			key: 'summary',
			label: 'Summary',
			instructions: 'What this document in particular says.',
			kind: { type: 'text' as const },
			reason: false
		},
		{
			key: 'people',
			label: 'People',
			instructions: 'People named in the document.',
			kind: { type: 'list' as const, max: 30 },
			reason: false
		},
		{
			key: 'places',
			label: 'Places',
			instructions: 'Places named in the document.',
			kind: { type: 'list' as const, max: 20 },
			reason: false
		},
		{
			key: 'themes',
			label: 'Themes',
			instructions: 'The themes of the list the document deals with.',
			kind: {
				type: 'choices' as const,
				values: ['Education', 'Pilgrimage', 'Mosques', 'Trade']
			},
			reason: false
		},
		{
			key: 'tone',
			label: 'Tone',
			instructions: 'How the document presents its main subject.',
			kind: { type: 'choice' as const, values: ['Positive', 'Neutral', 'Negative', 'Mixed'] },
			reason: true
		}
	]
};

const analysisSetups = [setupA, setupB].map((s, i) => ({
	...s,
	id: `00000000-0000-0000-0000-00000000000${i ? 'e' : 'd'}`,
	prompt: { ...s.prompt, preset_name: 'People, places and tone', schema: analysisSchema }
}));

export const analysisJob: Job = {
	...job,
	id: '00000000-0000-0000-0000-0000000000j3',
	name: say('Bulletin, people and places', 'Bulletin, personnes et lieux'),
	task: 'analysis',
	sources: [article],
	setups: analysisSetups
};

const analysisAnswers = [
	[
		{
			key: 'summary',
			value:
				"Le Gouverneur général reçoit à Dakar les délégués de la Mission catholique et de l'Union culturelle musulmane sur l'enseignement et le pèlerinage ; à Bamako, deux cents fidèles désignent une commission pour la réfection du minaret."
		},
		{ key: 'people', value: ['Gouverneur général', 'imam'] },
		{
			key: 'places',
			value: ['Dakar', 'Bamako']
		},
		{ key: 'themes', value: ['Education', 'Pilgrimage'] },
		{
			key: 'tone',
			value: 'Neutral',
			reason: 'The bulletin reports the meetings without judging them.'
		}
	],
	[
		{
			key: 'summary',
			value:
				'Audience du Gouverneur général avec les délégués catholiques et musulmans à Dakar, et réunion de deux cents fidèles à la mosquée de Bamako.'
		},
		{ key: 'people', value: ['Gouverneur général', 'commandant de cercle'] },
		{
			key: 'places',
			value: ['Dakar', 'Bamako', 'mosquée de Bamako']
		},
		{ key: 'themes', value: ['Pilgrimage', 'Mosques'] },
		{
			key: 'tone',
			value: 'Positive',
			reason: 'The meetings are described as cordial and constructive.'
		}
	]
];

export const analysisPieces: PieceView[] = analysisSetups.map((s, i) => ({
	setup_id: s.id,
	source_id: article.id,
	index: 0,
	piece: { kind: 'whole' as const },
	status: 'done' as const,
	error: null,
	ai_text: '',
	corrected_text: null,
	reviewed: i === 0,
	model_version: `${s.model}-001`,
	cost_usd: 0.004,
	segments: [],
	ai_fields: analysisAnswers[i],
	corrected_fields: null,
	speakers: [],
	speaker_names: {},
	source_text: null,
	truncated: false
}));

/** The agreement of the sample analysis's two set-ups over its one document, as `job_agreement`
 * counts it from their answers above: the people and places they share out of those either
 * found, and the tone, on which they differ (one document: no chance to set aside, so a kappa
 * of 0). */
export function analysisAgreement(): JobAgreement {
	const [first, second] = analysisSetups.map((s) => s.id) as [string, string];
	const pair = (agreement: number, kappa: number | null) => ({
		first,
		second,
		pieces: 1,
		agreement,
		kappa
	});
	return {
		fields: [
			{ key: 'people', label: 'People', measure: 'overlap', pairs: [pair(1 / 3, null)] },
			{ key: 'places', label: 'Places', measure: 'overlap', pairs: [pair(2 / 3, null)] },
			{ key: 'tone', label: 'Tone', measure: 'choice', pairs: [pair(0, 0)] }
		]
	};
}

/** What `rename_listed` does to the sample: the name renamed (`to`) or taken out (`to` null) in
 * the field's corrected answer of each analysis set-up that lists it, a name already there not
 * listed twice, as `core::list_items` does; gives back those set-ups' corrections as they stood,
 * for *Undo* (`save_corrections`). */
export function renameListed(a: Record<string, unknown>): Correction[] {
	const same = (v: unknown) =>
		typeof v === 'string' && v.trim().toLowerCase() === String(a.from).trim().toLowerCase();
	const to = typeof a.to === 'string' ? a.to : null;
	const changed = analysisPieces
		.filter((v) => v.source_id === a.sourceId && v.index === a.index && v.status !== 'failed')
		.filter((v) => {
			const value = (v.corrected_fields ?? v.ai_fields).find((f) => f.key === a.key)?.value;
			return Array.isArray(value) && value.some(same);
		});
	const before: Correction[] = changed.map((v) => ({
		job_id: analysisJob.id,
		setup_id: v.setup_id,
		source_id: v.source_id,
		index: v.index,
		text: v.corrected_text,
		fields: v.corrected_fields ?? undefined,
		reviewed: v.reviewed,
		updated_at: 0
	}));
	for (const v of changed) {
		v.corrected_fields = (v.corrected_fields ?? v.ai_fields).map((f): FieldAnswer => {
			const listed = f.value;
			if (f.key !== a.key || !Array.isArray(listed)) return f;
			const names = listed
				.filter((n): n is string => typeof n === 'string')
				.flatMap((n) => (same(n) ? (to === null ? [] : [to]) : [n]));
			return { ...f, value: names.filter((n, i) => names.indexOf(n) === i) };
		});
	}
	return before;
}

/** The items in what was typed to add to a list, as `core::list_items::split_items` reads it:
 * one per line or between semicolons, tidied, blank ones and repeats left out. */
function splitItems(text: string): string[] {
	const out: string[] = [];
	for (const raw of text.split(/[;\n\r]/)) {
		const item = raw.split(/\s+/).filter(Boolean).join(' ');
		if (item && !out.some((o) => o.toLowerCase() === item.toLowerCase())) out.push(item);
	}
	return out;
}

/** What `add_listed` does to the sample: the items added at the end of the field's corrected
 * answer of each analysis set-up that read the piece, one already listed not added twice, a
 * field of choices taking only its choices as spelled there, as `Engine::add_listed` does. */
export function addListed(a: Record<string, unknown>): ListedAdded {
	const wanted = splitItems((Array.isArray(a.items) ? a.items : []).map(String).join('\n'));
	const field = analysisSchema.fields.find((f) => f.key === a.key);
	const same = (x: string, y: string) => x.trim().toLowerCase() === y.trim().toLowerCase();
	const result: ListedAdded = { before: [], added: [], already: [], refused: [] };
	if (!field || (field.kind.type !== 'list' && field.kind.type !== 'choices')) return result;
	const choices = 'values' in field.kind ? field.kind.values : null;
	const accepted = wanted.flatMap((item) => {
		if (!choices) return [item];
		const choice = choices.find((c) => same(c, item));
		if (!choice) result.refused.push(item);
		return choice ? [choice] : [];
	});
	for (const v of analysisPieces.filter(
		(v) => v.source_id === a.sourceId && v.index === a.index && v.status !== 'failed'
	)) {
		const answers = v.corrected_fields ?? v.ai_fields;
		const at = answers.find((f) => f.key === a.key)?.value;
		const listed = Array.isArray(at) ? at.filter((n): n is string => typeof n === 'string') : [];
		const fresh = accepted.filter((item) => !listed.some((n) => same(n, item)));
		if (fresh.length === 0) continue;
		result.before.push({
			job_id: analysisJob.id,
			setup_id: v.setup_id,
			source_id: v.source_id,
			index: v.index,
			text: v.corrected_text,
			fields: v.corrected_fields ?? undefined,
			reviewed: v.reviewed,
			updated_at: 0
		});
		const value = [...listed, ...fresh];
		v.corrected_fields = answers.some((f) => f.key === a.key)
			? answers.map((f): FieldAnswer => (f.key === a.key ? { ...f, value } : f))
			: [...answers, { key: String(a.key), value }];
		for (const item of fresh) {
			if (!result.added.some((n) => same(n, item))) result.added.push(item);
		}
	}
	result.already = accepted.filter((item) => !result.added.some((n) => same(n, item)));
	return result;
}
