// A translation looked at beside its original (#679), for the pretend back end: a report of four
// typed pages, its French text translated into English. On the first page a year is written
// otherwise and a term of the glossary is not used; on the second a paragraph is missing; the
// third has nothing to look at; the fourth is short, and has a distance converted that the
// researcher found right. What is told of them is written here as `core::translated` tells it, and
// goes once a correction has what was missing. Development builds only.

import type { Correction } from '../bindings/Correction.js';
import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { TextSpan } from '../bindings/TextSpan.js';
import type { TranslationChecks } from '../bindings/TranslationChecks.js';
import type { TranslationDoubt } from '../bindings/TranslationDoubt.js';
import type { TranslationDoubtAbout } from '../bindings/TranslationDoubtAbout.js';
import { correctionJob, gallica } from './mockContents.js';
import { progressOf } from './mockLarge.js';
import { say } from './mockNames.js';

declare global {
	interface Window {
		/** Where the job's report was last asked to be written. */
		__kalamuTranslationReport?: string;
	}
}

export const TRANSLATION_JOB = '00000000-0000-0000-0000-0000000000jt';
const SETUP = '00000000-0000-0000-0000-0000000000t1';

export const report = {
	...gallica,
	id: '00000000-0000-0000-0000-0000000000t2',
	path: 'C:\\Archives\\Cercles\\dori-rapport-1957-1.pdf',
	file_name: 'dori-rapport-1957-1.pdf',
	sha256: '7e'.repeat(32),
	page_count: 4
};

export const translationJob: Job = {
	...correctionJob,
	id: TRANSLATION_JOB,
	name: say('Dori reports, in English', 'Rapports de Dori, en anglais'),
	task: 'translation',
	sources: [report],
	setups: [
		{
			...correctionJob.setups[0],
			id: SETUP,
			label: 'claude-sonnet-5-6',
			provider: 'anthropic',
			model: 'claude-sonnet-5-6',
			options: { ...correctionJob.setups[0].options, glossary: 'médersa = medersa' }
		}
	],
	settings: { ...correctionJob.settings, languages: { mode: 'explicit', languages: ['en'] } }
};

/** A page: its text, its translation, and what is told of it. */
interface Page {
	original: string[];
	translation: string[];
	told: {
		about: TranslationDoubtAbout;
		/** The paragraphs it is about, by their place, from the first to the last. */
		in: [number, number];
		named?: string;
		/** The paragraph of the translation that stands for it, or the one it would follow. */
		by?: number;
		after?: number;
		accepted?: boolean;
	}[];
}

const PAGES: Page[] = [
	{
		original: [
			'Rapport politique du cercle de Dori, premier trimestre',
			'Le commandant de cercle a visité quarante-deux villages entre le 12 janvier et le 18 mars 1957. Les notables se plaignent du prix du mil, passé de 15 à 22 francs le kilo.',
			'Les marabouts de Sebba ont demandé l’ouverture d’une médersa. Le comité a réuni 340 signatures, remises au commandant le jour du marché.'
		],
		translation: [
			'Political report of the district of Dori, first quarter',
			'The district commander visited forty-two villages between 12 January and 18 March 1975. The notables complain about the price of millet, which rose from 15 to 22 francs a kilo.',
			'The marabouts of Sebba asked for a Koranic school to be opened. The committee gathered 340 signatures, handed to the commander on market day.'
		],
		told: [
			{
				about: { kind: 'number', written: '1957', instead: ['1975'] },
				in: [1, 1],
				named: '1957',
				by: 1
			},
			{
				about: { kind: 'term', written: 'médersa', translation: 'medersa' },
				in: [2, 2],
				named: 'médersa',
				by: 2
			}
		]
	},
	{
		original: [
			'La tournée s’est achevée à Bani, où l’imam a reçu le commandant devant la grande mosquée.',
			'L’imam a exposé longuement les difficultés des pèlerins, retenus trois semaines à Ouagadougou faute de papiers, et a demandé qu’un agent du cercle les accompagne au prochain départ.',
			'Le commandant a promis de transmettre la demande au chef-lieu.'
		],
		translation: [
			'The tour ended in Bani, where the imam received the commander in front of the great mosque.',
			'The commander promised to pass the request on to the capital of the colony.'
		],
		told: [{ about: { kind: 'paragraphs', count: 1 }, in: [1, 1], after: 0 }]
	},
	{
		original: ['Les récoltes ont été bonnes dans l’ensemble du cercle.'],
		translation: ['The harvests were good across the whole district.'],
		told: []
	},
	{
		original: [
			'La piste de Gorom-Gorom est coupée sur 12 kilomètres depuis les pluies.',
			'Les transporteurs demandent sa réfection avant la foire de novembre, faute de quoi les commerçants de Gao passeront par Niamey et les droits de marché seront perdus pour le cercle.'
		],
		translation: [
			'The Gorom-Gorom track has been cut for 7.5 miles since the rains. The hauliers ask for repairs.'
		],
		told: [
			{ about: { kind: 'length', percent: 48 }, in: [0, 1], by: 0 },
			{
				about: { kind: 'number', written: '12', instead: ['7.5'] },
				in: [0, 0],
				named: '12',
				by: 0,
				accepted: true
			}
		]
	}
];

/** Where paragraphs `from` to `to` stand in a page's text, set a blank line apart. */
function paragraphs(page: string[], from: number, to: number): TextSpan {
	const start = page.slice(0, from).reduce((at, p) => at + p.length + 2, 0);
	return { start, end: start + page.slice(from, to + 1).join('\n\n').length };
}

function doubtsOf(page: Page, index: number): TranslationDoubt[] {
	return page.told.map(({ about, in: [from, to], named, by, after, accepted = false }, i) => {
		const original = paragraphs(page.original, from, to);
		const at = named ? original.start + page.original[from].indexOf(named) : 0;
		const place = after === undefined ? 0 : paragraphs(page.translation, after, after).end;
		return {
			about,
			original,
			...(named ? { named: { start: at, end: at + named.length } } : {}),
			translation:
				by === undefined ? { start: place, end: place } : paragraphs(page.translation, by, by),
			key: `${index}${i}`.padStart(16, '0'),
			accepted
		};
	});
}

/** Whether a page's text has what one was told for. */
function has(text: string, { about }: TranslationDoubt): boolean {
	switch (about.kind) {
		case 'number':
			return text.includes(about.written);
		case 'term':
			return text.includes(about.translation);
		case 'paragraphs':
			return text.split('\n\n').length > 2;
		case 'length':
			return text.length > 200;
	}
}

const pieces: PieceView[] = PAGES.map((page, index) => ({
	setup_id: SETUP,
	source_id: report.id,
	index,
	piece: { kind: 'page', number: index + 1 },
	status: 'done',
	error: null,
	ai_text: page.translation.join('\n\n'),
	corrected_text: null,
	reviewed: false,
	model_version: 'claude-sonnet-5-6',
	cost_usd: 0.004,
	segments: [],
	ai_fields: [],
	corrected_fields: null,
	speakers: [],
	speaker_names: {},
	source_text: page.original.join('\n\n'),
	truncated: false,
	translation_doubts: doubtsOf(page, index)
}));

/** A page kept as the researcher leaves it, with what is still told of it. */
function saved(c: Correction): unknown {
	const piece = pieces[c.index];
	piece.corrected_text = c.text;
	piece.reviewed = c.reviewed;
	const told = doubtsOf(PAGES[c.index], c.index);
	const text = c.text;
	piece.translation_doubts = c.reviewed
		? undefined
		: told.filter((doubt) => text === null || !has(text, doubt));
	return {
		setup_id: c.setup_id,
		source_id: c.source_id,
		index: c.index,
		corrected_text: c.text,
		corrected_fields: null,
		reviewed: c.reviewed,
		translation_doubts: piece.translation_doubts
	};
}

function checks(): TranslationChecks {
	const told = pieces.map((p) => p.translation_doubts ?? []);
	const left = told.map((doubts) => doubts.filter((d) => !d.accepted).length);
	const first = left.findIndex((n) => n > 0);
	return {
		counts: {
			pages: pieces.length,
			not_compared: 0,
			reviewed: pieces.filter((p) => p.reviewed).length,
			pages_to_look_at: left.filter((n) => n > 0).length,
			to_look_at: left.reduce((all, n) => all + n, 0),
			found_right: told.flat().filter((d) => d.accepted).length
		},
		next: first < 0 ? null : { setup_id: SETUP, source_id: report.id, index: first }
	};
}

/** Listed among the jobs only where the preview is of it, so the other screens' lists stay as
 * they are. */
export function translationListed(like: JobSummary | undefined): JobSummary[] {
	if (typeof location === 'undefined' || !like) return [];
	if (!/translation/.test(new URLSearchParams(location.search).get('view') ?? '')) return [];
	return [
		{
			...like,
			id: TRANSLATION_JOB,
			name: translationJob.name,
			task: 'translation',
			status: 'completed',
			source_count: 1,
			setup_count: 1,
			pieces_total: pieces.length,
			pieces_finished: pieces.length,
			pieces_failed: 0,
			pieces_truncated: 0,
			models: ['claude-sonnet-5-6'],
			workflow: null
		}
	];
}

/** Where the job's report goes, under the name offered. */
function savedAt(a: Record<string, unknown>): string | undefined {
	const { defaultPath = '' } = (a.options ?? {}) as { defaultPath?: string };
	const ours = defaultPath.startsWith(translationJob.name);
	return ours ? `C:\\Users\\you\\Documents\\${defaultPath}` : undefined;
}

/** Answers for this job; undefined for any other. */
export function translationCommand(cmd: string, a: Record<string, unknown>): unknown {
	if (cmd === 'plugin:dialog|save') return savedAt(a);
	const correction = a.correction as Correction | undefined;
	if ((a.jobId ?? a.id ?? correction?.job_id) !== TRANSLATION_JOB) return undefined;
	switch (cmd) {
		case 'get_job':
			return translationJob;
		case 'source_pieces':
			return structuredClone(pieces);
		case 'job_scores':
			return { total: [], sources: [] };
		case 'job_progress':
			return progressOf(pieces, a.sources as string[]);
		case 'job_outputs': {
			const stem = report.path.replace(/\.pdf$/, '.translation');
			const files = ['txt', 'docx', 'provenance.json'].map((end) => `${stem}.${end}`);
			return { files, unplaced: null };
		}
		case 'save_correction':
			return saved(correction!);
		case 'translation_checks':
			return checks();
		case 'accept_translation_doubt': {
			const told = pieces[Number(a.index)].translation_doubts;
			const doubt = told?.find((d) => d.key === a.key);
			if (doubt) doubt.accepted = a.accepted === true;
			return null;
		}
		case 'export_translation_report':
			window.__kalamuTranslationReport = String(a.path);
			return [];
		default:
			return undefined;
	}
}
