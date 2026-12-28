// An article read for a literature review in the browser preview (`?mock&view=review-evidence`):
// an invented enquiry in French into who pays for a neighbourhood's mosque, extracted from its
// pages, frozen and answered with "Evidence for a literature review", each answer over the
// passages that show it. It holds what the review is for: a source the authors only discuss
// taken for one of theirs, another author's finding taken for their own, a sentence that stands
// on two pages, an answer whose words are not in the text and one with none. `evidence-changed`
// has a page corrected since the analysis read it, `evidence-gone` the extraction deleted.
// Development builds only.

import type { CitedEdit } from '../bindings/CitedEdit.js';
import type { CitedEntry } from '../bindings/CitedEntry.js';
import type { CitedSource } from '../bindings/CitedSource.js';
import type { CitedValue } from '../bindings/CitedValue.js';
import type { Field } from '../bindings/Field.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { Turn } from '../bindings/Turn.js';
import defaultFields from '../i18n/defaultFields.json';
import { chars, editCited, quoteOf } from './mockCited.js';
import { EXPORT_OPTIONS, job, source } from './mockJobs.js';
import { say } from './mockNames.js';

export const EVIDENCE_JOB = '00000000-0000-0000-0000-0000000000v1';
export const ARTICLE_JOB = '00000000-0000-0000-0000-0000000000v2';

const flag = (name: string) => new URLSearchParams(location.search).has(name);
const PRESET = 'analysis.literature_evidence';

/** The article's paragraphs, page by page. */
const PAGES: string[][] = [
	[
		'Financer la mosquée de quartier : une enquête à Pikine',
		'Les études de la participation religieuse reposent surtout sur des sondages d’opinion. Nous soutenons que la construction d’une mosquée se décide entre voisins, bien avant que l’État ou un bailleur n’intervienne.'
	],
	[
		'Nous avons mené quarante entretiens avec des membres de comités de mosquée, de janvier à juin 2018.',
		'Les registres de cotisation de trois comités nous ont été ouverts. Les archives de la mairie n’ont pas pu être consultées.'
	],
	[
		'Dans les trois quartiers, les femmes versent les cotisations les plus régulières, sans siéger au comité.',
		'Sylla (2015) montre que le nombre de mosquées a doublé en dix ans dans la même banlieue.',
		'Le comité rend ses comptes après la prière du vendredi.'
	],
	[
		'Le comité rend ses comptes après la prière du vendredi. Personne ne les lui demande par écrit.',
		'Notre enquête porte sur trois quartiers seulement : elle ne dit rien des villes de l’intérieur.'
	]
];

/** The text as it was frozen: a paragraph a turn, a blank line between two. */
const article = (() => {
	const turns: Turn[] = [];
	const pages: number[] = [];
	let text = '';
	PAGES.forEach((paragraphs, page) => {
		for (const words of paragraphs) {
			if (text !== '') text += '\n\n';
			const start = chars(text);
			text += words;
			turns.push({ start, end: chars(text), speaker: null, start_ms: null, end_ms: null });
			pages.push(page + 1);
		}
	});
	return { text, turns, pages };
})();

const text = (key: string, value: string): FieldAnswer => ({ key, value });

/** An entry with its fields and its passages, each by its turn and words. */
function entry(id: number, answers: FieldAnswer[], passages: [number, string][]): CitedEntry {
	return { id, answers, evidence: passages.map(([n, words]) => quoteOf(article, n, words)) };
}

function cited(entries: CitedEntry[], more: Partial<CitedValue> = {}): CitedValue {
	const left = more.unsupported ?? [];
	return {
		entries,
		left_out: [...entries, ...left].reduce((n, e) => n + (e.rejected?.length ?? 0), 0),
		dropped: left.length,
		numbered: entries.length + left.length,
		...more
	};
}

const argument = cited([
	entry(
		1,
		[
			text(
				'argument',
				say(
					'A neighbourhood’s mosque is decided and paid for among neighbours, before the state or a donor steps in.',
					'La mosquée d’un quartier se décide et se paie entre voisins, avant que l’État ou un bailleur n’intervienne.'
				)
			)
		],
		[
			[
				2,
				'la construction d’une mosquée se décide entre voisins, bien avant que l’État ou un bailleur n’intervienne.'
			]
		]
	)
]);

const sources = cited(
	[
		entry(
			1,
			[
				text('source', say('Opinion surveys', 'Des sondages d’opinion')),
				text('kind', 'Survey or statistics'),
				text('role', 'Used by the authors')
			],
			[
				[
					2,
					'Les études de la participation religieuse reposent surtout sur des sondages d’opinion.'
				]
			]
		),
		entry(
			2,
			[
				text(
					'source',
					say(
						'Forty interviews with members of mosque committees, January to June 2018',
						'Quarante entretiens avec des membres de comités de mosquée, de janvier à juin 2018'
					)
				),
				text('kind', 'Interviews'),
				text('role', 'Used by the authors')
			],
			[[3, 'Nous avons mené quarante entretiens avec des membres de comités de mosquée']]
		),
		entry(
			3,
			[
				text(
					'source',
					say(
						'The contribution registers of three committees',
						'Les registres de cotisation de trois comités'
					)
				),
				text('kind', 'Archives'),
				text('role', 'Used by the authors')
			],
			[[4, 'Les registres de cotisation de trois comités nous ont été ouverts.']]
		)
	],
	{
		unsupported: [
			{
				id: 4,
				answers: [
					text('source', say('The town hall’s archives', 'Les archives de la mairie')),
					text('kind', 'Archives'),
					text('role', 'Used by the authors')
				],
				rejected: ['Les archives de la mairie de Pikine complètent les entretiens.']
			}
		]
	}
);

const findings = cited([
	entry(
		1,
		[
			text(
				'finding',
				say(
					'Women pay the most regular contributions, but do not sit on the committee.',
					'Les femmes versent les cotisations les plus régulières, mais ne siègent pas au comité.'
				)
			),
			text('whose', "The authors' own"),
			text('reported_from', '')
		],
		[[5, 'les femmes versent les cotisations les plus régulières, sans siéger au comité']]
	),
	{
		...entry(
			2,
			[
				text(
					'finding',
					say(
						'The number of mosques doubled in ten years.',
						'Le nombre de mosquées a doublé en dix ans.'
					)
				),
				text('whose', "The authors' own"),
				text('reported_from', '')
			],
			[
				[
					6,
					'Sylla (2015) montre que le nombre de mosquées a doublé en dix ans dans la même banlieue.'
				]
			]
		),
		rejected: ['Les mosquées ont doublé depuis 2005.']
	},
	{
		...entry(
			3,
			[
				text(
					'finding',
					say(
						'The committee gives an account of the money every Friday.',
						'Le comité rend compte de l’argent chaque vendredi.'
					)
				),
				text('whose', "The authors' own"),
				text('reported_from', '')
			],
			[]
		),
		evidence: [
			{
				...quoteOf(article, 7, 'Le comité rend ses comptes après la prière du vendredi.'),
				unsure: true
			}
		]
	}
]);

const limitations = cited(
	[
		entry(
			1,
			[
				text(
					'limitation',
					say(
						'Three neighbourhoods only: the towns inland are left out.',
						'Trois quartiers seulement : les villes de l’intérieur sont laissées de côté.'
					)
				)
			],
			[[9, 'Notre enquête porte sur trois quartiers seulement']]
		)
	],
	{
		unsupported: [
			{
				id: 2,
				answers: [
					text(
						'limitation',
						say('The interviews were not recorded.', 'Les entretiens n’ont pas été enregistrés.')
					)
				]
			}
		]
	}
);

const paper = {
	...source,
	id: '00000000-0000-0000-0000-0000000000v3',
	path: 'C:\\Articles\\ba-2019.pdf',
	file_name: 'ba-2019.pdf',
	page_count: PAGES.length
};
const extraction: Job['setups'][number] = {
	...job.setups[0],
	id: '00000000-0000-0000-0000-0000000000v4'
};
const frozen = {
	...source,
	id: '00000000-0000-0000-0000-0000000000v5',
	path: 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\snapshots\\ef.txt',
	file_name: 'ba-2019.txt',
	kind: 'text' as const,
	page_count: null,
	derived_from: {
		snapshot_id: 'snapshot-article',
		job_id: ARTICLE_JOB,
		setup_id: extraction.id,
		source_id: paper.id,
		original_path: paper.path
	}
};

const articleJob: Job = {
	...job,
	id: ARTICLE_JOB,
	name: say('Articles on mosques', 'Articles sur les mosquées'),
	task: 'text_extraction',
	sources: [paper],
	setups: [extraction],
	status: 'completed'
};

const setup: Job['setups'][number] = {
	id: '00000000-0000-0000-0000-0000000000v6',
	label: 'gemini-4-carbon',
	provider: 'gemini',
	model: 'gemini-4-carbon',
	prompt: {
		preset_id: PRESET,
		preset_name: 'Evidence for a literature review',
		template: '',
		text: '',
		user_prompt: '',
		schema: { fields: defaultFields[PRESET] as Field[] }
	},
	options: { temperature: null, diarize: false, timestamps: false, speakers: null }
};

export const evidenceJob: Job = {
	...job,
	id: EVIDENCE_JOB,
	name: say('Literature review: ba-2019.txt', 'État de l’art : ba-2019.txt'),
	task: 'analysis',
	sources: [frozen],
	setups: [setup],
	output: {
		formats: ['csv', 'json'],
		destination: { kind: 'beside_sources' },
		options: EXPORT_OPTIONS
	},
	status: 'completed'
};

const read = {
	status: 'done' as const,
	error: null,
	corrected_text: null,
	reviewed: false,
	segments: [],
	corrected_fields: null,
	speakers: [],
	speaker_names: {},
	source_text: null,
	truncated: false
};

const answers: PieceView = {
	...read,
	setup_id: setup.id,
	source_id: frozen.id,
	index: 0,
	piece: { kind: 'whole' },
	ai_text: '',
	model_version: 'gemini-4-carbon-001',
	cost_usd: 0.004,
	ai_fields: [
		text('type', 'Journal article'),
		{ key: 'central_argument', value: argument },
		{ key: 'sources_and_data', value: sources },
		{ key: 'findings', value: findings },
		{ key: 'limitations', value: limitations }
	]
};

const pagesRead: PieceView[] = PAGES.map((paragraphs, index) => ({
	...read,
	setup_id: extraction.id,
	source_id: paper.id,
	index,
	piece: { kind: 'page', number: index + 1 },
	ai_text: paragraphs.join('\n\n'),
	model_version: extraction.model,
	cost_usd: 0.001,
	ai_fields: []
}));

/** What was read of both, whose corrections are kept as every sample's. */
export const evidencePieces: PieceView[] = [answers, ...pagesRead];

/** The two jobs, listed only where the preview opens on this sample or on the literature review
 * it is part of (`?literature`), so that the other screens' lists stay as they are. */
export function evidenceListed(like: JobSummary | undefined): JobSummary[] {
	const opened =
		typeof location !== 'undefined' &&
		(new URLSearchParams(location.search).get('view') === 'review-evidence' || flag('literature'));
	if (!opened || !like) return [];
	return [articleJob, evidenceJob].map((j) => ({
		...like,
		id: j.id,
		name: j.name,
		task: j.task,
		pieces_total: j === articleJob ? PAGES.length : 1,
		pieces_finished: j === articleJob ? PAGES.length : 1,
		setup_count: 1,
		workflow: null
	}));
}

function citedSource(): CitedSource {
	const page2 = quoteOf(
		article,
		3,
		'Nous avons mené quarante entretiens avec des membres de comités de mosquée'
	);
	return {
		snapshot_id: 'snapshot-article',
		sha256: 'ef'.repeat(32),
		...article,
		opens: flag('evidence-gone') ? [] : article.pages.map((page) => page - 1),
		changed: flag('evidence-changed') ? [page2.anchor] : []
	};
}

export function evidenceCommand(cmd: string, a: Record<string, unknown>): unknown {
	const id = a.jobId ?? a.id;
	if (id !== EVIDENCE_JOB && id !== ARTICLE_JOB) return undefined;
	const mine = id === EVIDENCE_JOB;
	switch (cmd) {
		case 'get_job':
			return mine ? evidenceJob : articleJob;
		case 'source_pieces':
			return mine ? [answers] : pagesRead;
		case 'source_text':
			return mine ? article.text : undefined;
		case 'cited_source':
			return citedSource();
		case 'derived_state':
			return mine
				? [
						{
							source_id: frozen.id,
							from: frozen.derived_from,
							freshness: flag('evidence-gone')
								? 'gone'
								: flag('evidence-changed')
									? 'changed'
									: 'current'
						}
					]
				: [];
		case 'edit_cited':
			answers.corrected_fields = editCited(
				answers.corrected_fields ?? answers.ai_fields,
				String(a.key),
				a.change as CitedEdit,
				article
			);
			return null;
		default:
			return undefined;
	}
}
