// A quick decision job for the browser preview (`?mock&decision`, then the job): three files
// asked three questions, one of them a register of three pages, one of whose pages Google
// refused; its table as the engine reads it (`decision_table`, the numbers written here as
// Rust would give them) and its answers exported again; sorted and decided in
// `mockDecisionSort.ts`. `?rows=3000` adds as many files (`mockLarge.ts`), each answered as one
// of the three. Development builds only.

import type { DecisionTable } from '../bindings/DecisionTable.js';
import type { Job } from '../bindings/Job.js';
import type { ModelInfo } from '../bindings/ModelInfo.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PieceRead } from '../bindings/PieceRead.js';
import type { Question } from '../bindings/Question.js';
import type { QuestionRead } from '../bindings/QuestionRead.js';
import type { Said } from '../bindings/Said.js';
import type { SourceDecisions } from '../bindings/SourceDecisions.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import decisionModels from './decisionModels.json';
import { decisionSortCommand, modelsOf } from './mockDecisionSort.js';
import { largeRows } from './mockLarge.js';
import { say } from './mockNames.js';
import {
	HANDWRITTEN,
	KIND_OF_DOCUMENT,
	LETTER,
	PRINTED_FORM,
	REPORT,
	SORTING_PAGES
} from './mockQuestions.js';

const LEVELS = [
	say('Illegible', 'Illisible'),
	say('Hard to read', 'Difficile à lire'),
	say('Easy to read', 'Facile à lire')
];

const QUESTIONS: Question[] = [
	{
		key: 'handwritten',
		instructions: HANDWRITTEN,
		kind: { type: 'yes_no' }
	},
	{
		key: 'kind',
		instructions: KIND_OF_DOCUMENT,
		kind: {
			type: 'choice',
			options: [
				{ id: LETTER, description: '' },
				{ id: REPORT, description: '' },
				{ id: PRINTED_FORM, description: '' }
			]
		}
	},
	{
		key: 'legible',
		instructions: say('How legible is this page?', 'Cette page est-elle facile à lire ?'),
		kind: { type: 'scale', levels: LEVELS }
	}
];

const SETUP_ID = '00000000-0000-0000-0000-0000000000da';
const SETUP_ID_B = '00000000-0000-0000-0000-0000000000db';
const sourceIds = ['d1', 'd2', 'd3'].map((n) => `00000000-0000-0000-0000-0000000000${n}`);
const files = ['register-1932.pdf', 'letter-04.jpg', 'circular-12.jpg'];
export const DECISION_TEXT_SOURCE = '00000000-0000-0000-0000-0000000000d4';
export const DECISION_AUDIO_SOURCE = '00000000-0000-0000-0000-0000000000d5';
export const DECISION_VIDEO_SOURCE = '00000000-0000-0000-0000-0000000000d6';
export const DECISION_YOUTUBE_SOURCE = '00000000-0000-0000-0000-0000000000d7';

const queryParams = () =>
	typeof location !== 'undefined' ? new URLSearchParams(location.search) : new URLSearchParams();
const withExtraMedia = () => {
	const p = queryParams();
	return (p.get('view') ?? '').startsWith('review-decision-') || p.has('decisionMedia');
};
const withCompare = () => queryParams().has('decisionCompare');

export const decisionJob: Job = {
	id: '00000000-0000-0000-0000-0000000000dj',
	name: say('Sorting the 1932 box', 'Tri du carton de 1932'),
	task: 'quick_decision',
	created_at: Date.now() - 1_800_000,
	sources: files.map((file_name, i) => ({
		id: sourceIds[i],
		path: `C:\\Archives\\Box 1932\\${file_name}`,
		file_name,
		sha256: `${i}`.repeat(64),
		size_bytes: 900_000,
		kind: i === 0 ? ('pdf' as const) : ('image' as const),
		page_count: i === 0 ? 3 : null,
		duration_ms: null,
		split_spreads: false,
		even_out_volume: false
	})),
	setups: [
		{
			id: SETUP_ID,
			label: 'gemini-decision-2',
			provider: 'gemini',
			model: 'gemini-decision-2',
			prompt: {
				preset_id: null,
				preset_name: SORTING_PAGES,
				template: '',
				text: '',
				user_prompt: ''
			},
			options: {
				temperature: null,
				diarize: false,
				timestamps: false,
				speakers: null,
				questions: { questions: QUESTIONS },
				resolution: 'medium'
			}
		}
	],
	settings: {
		languages: { mode: 'auto' },
		sample_pages: null,
		line_breaks: null,
		pace: 'fast'
	},
	output: {
		formats: ['csv', 'xlsx', 'json'],
		destination: { kind: 'beside_sources' },
		options: { piece_markers: true, speaker_labels: true, timestamps: true }
	},
	status: 'completed_with_errors'
};

/** The files `?rows=` adds: each one of the three again, under an id and a name of its own. */
function more<T extends { file_name: string }>(
	three: T[],
	named: (id: string, file_name: string) => Partial<T>
): T[] {
	return Array.from({ length: largeRows() }, (_, i) => {
		const like = three[i % three.length];
		const number = String(i + 1).padStart(5, '0');
		const ending = like.file_name.slice(like.file_name.lastIndexOf('.'));
		return { ...like, ...named(`decided-${number}`, `scan-${number}${ending}`) };
	});
}

const extraMediaFiles: SourceFile[] = [
	{
		id: DECISION_TEXT_SOURCE,
		path: 'C:\\Archives\\Box 1932\\notes-1932.txt',
		file_name: 'notes-1932.txt',
		sha256: '4'.repeat(64),
		size_bytes: 2_400,
		kind: 'text',
		page_count: null,
		duration_ms: null,
		split_spreads: false,
		even_out_volume: false
	},
	{
		id: DECISION_AUDIO_SOURCE,
		path: 'C:\\Archives\\Box 1932\\interview-1932.wav',
		file_name: 'interview-1932.wav',
		sha256: '5'.repeat(64),
		size_bytes: 420_000,
		kind: 'audio',
		page_count: null,
		duration_ms: 9_000,
		split_spreads: false,
		even_out_volume: false
	},
	{
		id: DECISION_VIDEO_SOURCE,
		path: 'C:\\Archives\\Box 1932\\clip-1932.mp4',
		file_name: 'clip-1932.mp4',
		sha256: '6'.repeat(64),
		size_bytes: 1_800_000,
		kind: 'video',
		page_count: null,
		duration_ms: 9_000,
		split_spreads: false,
		even_out_volume: false
	},
	{
		id: DECISION_YOUTUBE_SOURCE,
		path: 'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
		file_name: 'Conférence Dakar 1958 [dQw4w9WgXcQ]',
		title: 'Conférence Dakar 1958',
		sha256: '7'.repeat(64),
		size_bytes: 0,
		kind: 'youtube',
		page_count: null,
		duration_ms: 120_000,
		split_spreads: false,
		even_out_volume: false
	}
];

/** The job with the files `?rows=` (or extra review media / comparison) adds. */
const wholeJob = (): Job => ({
	...decisionJob,
	setups: withCompare()
		? [
				...decisionJob.setups,
				{
					...decisionJob.setups[0],
					id: SETUP_ID_B,
					label: 'd1-2b',
					provider: 'decision',
					model: 'd1-2b'
				}
			]
		: decisionJob.setups,
	sources: [
		...decisionJob.sources,
		...(withExtraMedia() ? extraMediaFiles : []),
		...more<SourceFile>(decisionJob.sources, (id, file_name) => ({
			id,
			file_name,
			path: `C:\\Archives\\Box 1932\\${file_name}`
		}))
	]
});

/** Listed under `?decision`, `?projectDecision` or decision views, so other previews keep their lists. */
export function decisionListed(like: JobSummary | undefined): JobSummary[] {
	const params = typeof location !== 'undefined' ? new URLSearchParams(location.search) : null;
	const view = params?.get('view') ?? '';
	const shown =
		params !== null &&
		(params.has('decision') ||
			params.has('projectDecision') ||
			view === 'jobs-decision' ||
			view.startsWith('review-decision'));
	return shown && like
		? [
				{
					...like,
					id: decisionJob.id,
					name: decisionJob.name,
					task: 'quick_decision',
					status: 'completed_with_errors',
					source_count: 3,
					setup_count: withCompare() ? 2 : 1,
					pieces_total: 5,
					pieces_finished: 4,
					pieces_failed: 1,
					pieces_truncated: 0,
					cost_usd: 0.0004,
					models: withCompare() ? ['gemini-decision-2', 'd1-2b'] : ['gemini-decision-2'],
					workflow: null
				}
			]
		: [];
}

const yesNo = (yes: number): Said => ({
	type: 'yes_no',
	answer: yes >= 0.5,
	yes,
	sure: Math.max(yes, 1 - yes)
});
function choice(p: [number, number, number]): Said {
	const options = [LETTER, REPORT, PRINTED_FORM].map((option, i) => ({
		option,
		probability: p[i]
	}));
	const best = options.reduce((a, b) => (b.probability > a.probability ? b : a));
	return { type: 'choice', option: best.option, probability: best.probability, options };
}
function scale(p: [number, number, number]): Said {
	const level = p.indexOf(Math.max(...p)) + 1;
	const mean = p.reduce((sum, q, i) => sum + q * (i + 1), 0);
	return {
		type: 'scale',
		level,
		description: LEVELS[level - 1],
		probability: p[level - 1],
		mean,
		levels: p
	};
}
const answers = (h: Said, k: Said, l: Said): QuestionRead[] => [
	{ key: 'handwritten', said: h },
	{ key: 'kind', said: k },
	{ key: 'legible', said: l }
];
const page = (number: number) => ({ kind: 'page' as const, number });

const registerPieces: PieceRead[] = [
	{
		index: 0,
		piece: page(1),
		standing: 'read',
		answers: answers(yesNo(0.12), choice([0.1, 0.8, 0.1]), scale([0.05, 0.25, 0.7]))
	},
	{
		index: 1,
		piece: page(2),
		standing: 'read',
		answers: answers(yesNo(0.88), choice([0.3, 0.6, 0.1]), scale([0.1, 0.6, 0.3]))
	},
	{
		index: 2,
		piece: page(3),
		standing: 'blocked',
		error: 'Google refused to read this page (its content was blocked).',
		reason: { id: 'provider.blocked' },
		answers: []
	}
];

/** A file of one page, read whole. */
const onePage = (i: number, said: QuestionRead[]): SourceDecisions => ({
	source_id: sourceIds[i],
	file_name: files[i],
	read: {
		answers: said,
		pieces: [{ index: 0, piece: { kind: 'whole' }, standing: 'read', answers: said }]
	}
});

const sources: SourceDecisions[] = [
	{
		source_id: sourceIds[0],
		file_name: files[0],
		read: {
			answers: [
				{ key: 'handwritten', said: yesNo(0.88), piece: page(2) },
				{ key: 'kind', said: choice([0.2, 0.7, 0.1]) },
				{ key: 'legible', said: scale([0.075, 0.425, 0.5]) }
			],
			pieces: registerPieces
		}
	},
	onePage(1, answers(yesNo(0.97), choice([0.93, 0.04, 0.03]), scale([0.2, 0.7, 0.1]))),
	onePage(2, answers(yesNo(0.04), choice([0.05, 0.15, 0.8]), scale([0.01, 0.09, 0.9])))
];

const extraMediaDecisions: SourceDecisions[] = [
	{
		source_id: DECISION_TEXT_SOURCE,
		file_name: 'notes-1932.txt',
		read: {
			answers: answers(yesNo(0.08), choice([0.1, 0.85, 0.05]), scale([0.02, 0.08, 0.9])),
			pieces: [
				{
					index: 0,
					piece: { kind: 'whole' },
					standing: 'read',
					answers: answers(yesNo(0.08), choice([0.1, 0.85, 0.05]), scale([0.02, 0.08, 0.9]))
				}
			]
		}
	},
	{
		source_id: DECISION_AUDIO_SOURCE,
		file_name: 'interview-1932.wav',
		read: {
			answers: answers(yesNo(0.15), choice([0.2, 0.72, 0.08]), scale([0.1, 0.3, 0.6])),
			pieces: [
				{
					index: 0,
					piece: { kind: 'segment', index: 0, start_ms: 0, end_ms: 9_000 },
					standing: 'read',
					answers: answers(yesNo(0.15), choice([0.2, 0.72, 0.08]), scale([0.1, 0.3, 0.6]))
				}
			]
		}
	},
	{
		source_id: DECISION_VIDEO_SOURCE,
		file_name: 'clip-1932.mp4',
		read: {
			answers: answers(yesNo(0.62), choice([0.12, 0.78, 0.1]), scale([0.08, 0.42, 0.5])),
			pieces: [
				{
					index: 0,
					piece: { kind: 'whole' },
					standing: 'read',
					answers: answers(yesNo(0.62), choice([0.12, 0.78, 0.1]), scale([0.08, 0.42, 0.5]))
				}
			]
		}
	},
	{
		source_id: DECISION_YOUTUBE_SOURCE,
		file_name: 'Conférence Dakar 1958 [dQw4w9WgXcQ]',
		read: {
			answers: answers(yesNo(0.05), choice([0.06, 0.86, 0.08]), scale([0.04, 0.16, 0.8])),
			pieces: [
				{
					index: 0,
					piece: { kind: 'whole' },
					standing: 'read',
					answers: answers(yesNo(0.05), choice([0.06, 0.86, 0.08]), scale([0.04, 0.16, 0.8]))
				}
			]
		}
	}
];

const compareRegisterPieces: PieceRead[] = [
	{
		index: 0,
		piece: page(1),
		standing: 'read',
		answers: answers(yesNo(0.24), choice([0.18, 0.72, 0.1]), scale([0.1, 0.3, 0.6]))
	},
	{
		index: 1,
		piece: page(2),
		standing: 'read',
		answers: answers(yesNo(0.79), choice([0.45, 0.45, 0.1]), scale([0.15, 0.55, 0.3]))
	},
	{
		index: 2,
		piece: page(3),
		standing: 'read',
		answers: answers(yesNo(0.31), choice([0.2, 0.65, 0.15]), scale([0.2, 0.5, 0.3]))
	}
];

export function decisionTable(): DecisionTable {
	const allSources = [
		...sources,
		...(withExtraMedia() ? extraMediaDecisions : []),
		...more<SourceDecisions>(sources, (source_id, file_name) => ({ source_id, file_name }))
	];
	const first = {
		setup_id: SETUP_ID,
		label: 'gemini-decision-2',
		question_set: SORTING_PAGES,
		resolution: 'medium',
		models: modelsOf(),
		questions: QUESTIONS,
		sources: allSources
	};
	return {
		job_id: decisionJob.id,
		setups: withCompare()
			? [
					first,
					{
						setup_id: SETUP_ID_B,
						label: 'd1-2b',
						question_set: SORTING_PAGES,
						resolution: 'medium',
						models: ['d1-2b'],
						questions: QUESTIONS,
						sources: allSources.map((s) =>
							s.source_id === sourceIds[0]
								? {
										...s,
										read: {
											answers: [
												{ key: 'handwritten', said: yesNo(0.79), piece: page(2) },
												{ key: 'kind', said: choice([0.28, 0.61, 0.11]) },
												{ key: 'legible', said: scale([0.15, 0.45, 0.4]) }
											],
											pieces: compareRegisterPieces
										}
									}
								: s
						)
					}
				]
			: [first]
	};
}

declare global {
	interface Window {
		/** What the preview's job page last exported: the job, the format and the folder. */
		__kalamuJobExported?: { jobId: string; format: string; folder: string; replace: boolean };
	}
}

/** The files the preview's job page exported. */
const copied = new Set<string>();

export function decisionCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'get_job':
			return a.id === decisionJob.id ? wholeJob() : undefined;
		case 'source_text':
			return a.jobId === decisionJob.id
				? 'Brazzaville, le 14 mars 1932.\nRapport annuel de la mission sur les écoles et dispensaires.'
				: undefined;
		case 'decision_table':
			return a.jobId === decisionJob.id ? decisionTable() : { job_id: a.jobId, setups: [] };
		case 'export_job_to': {
			const ending = a.format === 'xlsx' ? 'xlsx' : a.format === 'json' ? 'json' : 'csv';
			const file = `${String(a.folder)}\\Sorting the 1932 box.${ending}`;
			// Exported there before: asked about first.
			if (copied.has(file) && !a.replace) return { files: [], there: [file] };
			copied.add(file);
			window.__kalamuJobExported = {
				jobId: String(a.jobId),
				format: String(a.format),
				folder: String(a.folder),
				replace: a.replace === true
			};
			return { files: [file], there: [] };
		}
		default:
			return decisionSortCommand(cmd, a, decisionTable);
	}
}

/** A quick decision's cost as the engine reckons it, simplified: the sample's 120 pages at the
 * tokens a page is billed at the level of detail chosen (the model's usual one when none), at
 * its input price; so the estimate follows the level, as it does in the app. */
export function decisionCost(
	request: { task: string },
	setup: { model: string; options: { resolution?: string } }
): { estimate: { usd: number; economy_usd: null } } | Record<string, never> {
	if (request.task !== 'quick_decision') return {};
	const model = (decisionModels as unknown as ModelInfo[]).find((m) => m.id === setup.model);
	const level = setup.options.resolution ?? model?.image_detail;
	const tokens = model?.resolutions?.find((r) => r.name === level)?.page_tokens ?? 560;
	const price = model?.pricing.input_per_mtok ?? 0.1;
	return { estimate: { usd: (120 * tokens * price) / 1_000_000, economy_usd: null } };
}
