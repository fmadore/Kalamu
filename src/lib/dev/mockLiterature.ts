// A literature review for the browser preview (`?mock&view=project&literature`): the sample
// project turned into fourteen invented publications on who builds and pays for West Africa's
// mosques, twelve of them kept, read with *Evidence for a literature review* and with a reading
// grid of the researcher's own. It holds one of each case a comparison table must tell apart: an
// article read with an earlier version of the prompt, one read twice, a scan that lacks a page,
// a text corrected since, a thesis never read, an article that failed, one waiting. The article
// whose review opens on its own (`view=review-evidence`) is the first of them. Development
// builds only.

import type { CitedEvidence } from '../bindings/CitedEvidence.js';
import type { CitedValue } from '../bindings/CitedValue.js';
import type { Document } from '../bindings/Document.js';
import type { Field } from '../bindings/Field.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import defaultFields from '../i18n/defaultFields.json';
import { chars, quoteOf, type QuotedText } from './mockCited.js';
import { evidenceJob, evidencePieces } from './mockEvidence.js';
import { analysisJob, job, source } from './mockJobs.js';
import { say } from './mockNames.js';

export const literature = () =>
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('literature');

const DAY = 86_400_000;
const now = Date.now();
const PRESET = 'analysis.literature_evidence';
/** The researcher's own prompt. */
export const GRID = 'own-reading-grid';
const FLASH = { provider: 'gemini', model: 'gemini-3.8-flash' };
const CARBON = { provider: 'gemini', model: 'gemini-4-carbon' };

const EVIDENCE_FIELDS = defaultFields[PRESET] as Field[];
/** What the earlier version of that prompt asked: no limits, and the argument in other words. */
const EARLIER_FIELDS = EVIDENCE_FIELDS.filter((f) => f.key !== 'limitations').map((f) =>
	f.key === 'central_argument' ? { ...f, instructions: 'The argument of the text.' } : f
);
const own = (key: string, label: string, kind: Field['kind']): Field => ({
	key,
	label,
	instructions: '',
	kind,
	reason: false
});
const METHODS = ['Interviews', 'Observation', 'Archives', 'Survey', 'Press'];
const GRID_FIELDS: Field[] = [
	own('question', say('Research question', 'Question de recherche'), { type: 'text' }),
	own('framework', say('Theoretical framework', 'Cadre théorique'), { type: 'text' }),
	own('methods', say('Methods', 'Méthodes'), { type: 'choices', values: METHODS }),
	own('places', say('Places', 'Lieux'), { type: 'list', max: 10 }),
	own('period', say('Period studied', 'Période étudiée'), { type: 'text' })
];

/** An analysis of these publications, in its versions, the newest first. */
export interface Asked {
	id: string;
	preset_id: string;
	name: string;
	versions: { fingerprint: string; first_asked: number; fields: Field[] }[];
}
export const ASKED: Asked[] = [
	{
		id: 'evidence',
		preset_id: PRESET,
		name: 'Evidence for a literature review',
		versions: [
			{ fingerprint: 'e2c41f90', first_asked: now - 9 * DAY, fields: EVIDENCE_FIELDS },
			{ fingerprint: '7b03da15', first_asked: now - 44 * DAY, fields: EARLIER_FIELDS }
		]
	},
	{
		id: 'grid',
		preset_id: GRID,
		name: say('Reading grid', 'Grille de lecture'),
		versions: [{ fingerprint: '4d9e27c8', first_asked: now - 20 * DAY, fields: GRID_FIELDS }]
	}
];

/** A document as an analysis read it, or was to. */
export interface Reading {
	document: string;
	asked: string;
	version: number;
	job: Job;
	source: string;
	/** Not yet read, or that could not be; absent for one that was. */
	state?: 'waiting' | 'failed';
	answers: FieldAnswer[];
	text: QuotedText;
	/** The pages the text lacks. */
	missing?: number[];
	/** Its first passage was corrected since. */
	changed?: boolean;
	reviewed?: boolean;
	/** The fields the researcher corrected. */
	corrected?: string[];
}

/** Words of the text, on a page of it. */
type Passage = [page: number, words: string];
/** What *Evidence for a literature review* found in one. */
interface Says {
	type: string;
	argument?: [string, Passage];
	sources: [what: string, kind: string, role: string, from: Passage][];
	findings: [what: string, whose: string, reported: string, from: Passage][];
	limits?: [string, Passage][];
}
interface Paper {
	file: string;
	title: string;
	authors: string[];
	year: string;
	/** As Zotero gives it; two have none. */
	key?: string;
	decision?: 'Kept' | 'Set aside';
	tags?: string[];
	evidence?: (Partial<Omit<Reading, 'answers'>> & {
		says?: Says;
		by?: typeof FLASH;
		days?: number;
	})[];
	/** The question, the framework, the methods, the places and the period; an empty one is left
	 * without an answer. */
	grid?: [string, string, string[], string[], string] | 'waiting';
	scan?: number;
}

const USED = 'Used by the authors';
const DISCUSSED = 'Only discussed';
const THEIRS = "The authors' own";
const OTHERS = 'Reported from others';

const PAPERS: Paper[] = [
	{
		file: 'ba-2019.pdf',
		title: 'Financer la mosquée de quartier : une enquête à Pikine',
		authors: ['Ba'],
		year: '2019',
		key: 'ba_financer_2019',
		decision: 'Kept',
		tags: ['Senegal'],
		grid: [
			say('Who pays for a neighbourhood’s mosque?', 'Qui paie la mosquée d’un quartier ?'),
			'',
			['Interviews', 'Archives'],
			['Pikine'],
			'2018'
		]
	},
	{
		file: 'diallo-kone-2021.pdf',
		title: 'Counting the faithful: registers and authority in two Abidjan mosques',
		authors: ['Diallo', 'Koné'],
		year: '2021',
		key: 'diallo_counting_2021',
		decision: 'Kept',
		tags: ['Côte d’Ivoire'],
		evidence: [
			{
				version: 1,
				days: 42,
				by: FLASH,
				says: {
					type: 'Journal article',
					argument: [
						say(
							'Keeping the register gives its keeper more authority than leading the prayer.',
							'Tenir le registre donne plus d’autorité que diriger la prière.'
						),
						[
							2,
							'Whoever keeps the register, we argue, holds more authority than whoever leads the prayer.'
						]
					],
					sources: [
						[
							say(
								'The membership registers of two mosques, 1994 to 2019',
								'Les registres des membres de deux mosquées, de 1994 à 2019'
							),
							'Archives',
							USED,
							[4, 'We read the membership registers of both mosques, from 1994 to 2019.']
						],
						[
							say(
								'The archives of the ministry of the interior',
								'Les archives du ministère de l’Intérieur'
							),
							'Archives',
							DISCUSSED,
							[
								5,
								'The archives of the ministry of the interior, still closed, would tell another story.'
							]
						]
					],
					findings: [
						[
							say(
								'The registers were rewritten each time the committee changed.',
								'Les registres ont été réécrits à chaque changement de comité.'
							),
							THEIRS,
							'',
							[9, 'Both registers were rewritten every time a new committee took over.']
						]
					]
				}
			}
		],
		grid: [
			say(
				'What does a register do in the life of a mosque?',
				'Que fait un registre dans la vie d’une mosquée ?'
			),
			say('Anthropology of writing', 'Anthropologie de l’écrit'),
			['Archives', 'Observation'],
			['Adjamé', 'Yopougon'],
			'1994–2019'
		]
	},
	{
		file: 'traore-2017.pdf',
		title: 'Les associations de jeunes musulmans à Bobo-Dioulasso',
		authors: ['Traoré'],
		year: '2017',
		key: 'traore_associations_2017',
		decision: 'Kept',
		tags: ['Burkina Faso'],
		evidence: [
			{
				days: 6,
				says: {
					type: 'Book chapter',
					argument: [
						say(
							'Young people’s associations build so as not to wait for the elders.',
							'Les associations de jeunes construisent pour ne pas attendre les aînés.'
						),
						[1, 'Construire, pour ces jeunes, c’est refuser d’attendre les aînés.']
					],
					sources: [
						[
							say('Interviews with thirty members', 'Des entretiens avec trente membres'),
							'Interviews',
							USED,
							[3, 'Trente membres de quatre associations ont été rencontrés.']
						]
					],
					findings: [],
					limits: []
				}
			},
			{
				days: 8,
				by: FLASH,
				says: {
					type: 'Book chapter',
					sources: [
						[
							say('Thirty interviews', 'Trente entretiens'),
							'Interviews',
							USED,
							[3, 'Trente membres de quatre associations ont été rencontrés.']
						]
					],
					findings: []
				}
			}
		],
		grid: [
			say('How do the young come to build?', 'Comment les jeunes en viennent-ils à construire ?'),
			say('Sociology of generations', 'Sociologie des générations'),
			['Interviews'],
			['Bobo-Dioulasso'],
			'2010–2015'
		]
	},
	{
		file: 'sow-2015.pdf',
		title: 'Radio, sermons et publics féminins à Saint-Louis',
		authors: ['Sow'],
		year: '2015',
		key: 'sow_radio_2015',
		decision: 'Kept',
		tags: ['Senegal'],
		evidence: [
			{
				days: 7,
				reviewed: true,
				corrected: ['findings'],
				says: {
					type: 'Journal article',
					argument: [
						say(
							'Radio sermons raise money because women listen to them together.',
							'Les sermons à la radio font donner parce que les femmes les écoutent ensemble.'
						),
						[2, 'C’est l’écoute collective des femmes, et non la radio, qui fait donner.']
					],
					sources: [
						[
							say('Ninety hours of radio sermons', 'Quatre-vingt-dix heures de sermons à la radio'),
							'Press or media',
							USED,
							[3, 'Le corpus réunit quatre-vingt-dix heures d’émissions enregistrées en 2013.']
						],
						[
							say('Observation of six listening groups', 'L’observation de six groupes d’écoute'),
							'Fieldwork or observation',
							USED,
							[4, 'J’ai suivi six groupes d’écoute pendant le mois de Ramadan.']
						]
					],
					findings: [
						[
							say(
								'Four of the six groups paid for a mosque’s roof.',
								'Quatre des six groupes ont payé le toit d’une mosquée.'
							),
							THEIRS,
							'',
							[8, 'Quatre groupes sur six avaient déjà financé la toiture d’une mosquée.']
						]
					],
					limits: [
						[
							say(
								'Men’s listening groups were not studied.',
								'Les groupes d’écoute d’hommes n’ont pas été étudiés.'
							),
							[11, 'Je n’ai pas suivi de groupe d’hommes.']
						]
					]
				}
			}
		],
		grid: [
			say('What makes a listener give?', 'Qu’est-ce qui fait donner un auditeur ?'),
			say('Media reception', 'Réception des médias'),
			['Observation', 'Press'],
			['Saint-Louis'],
			'2013'
		]
	},
	{
		file: 'kabore-2020.pdf',
		title: 'L’école franco-arabe au Burkina Faso, 1960–2000',
		authors: ['Kaboré'],
		year: '2020',
		key: 'kabore_ecole_2020',
		decision: 'Kept',
		tags: ['Burkina Faso', 'Thesis']
	},
	{
		file: 'ndiaye-2018.pdf',
		title: 'Friday’s accounts: how mosque committees answer for money',
		authors: ['Ndiaye'],
		year: '2018',
		decision: 'Kept',
		tags: ['Senegal'],
		evidence: [
			{
				days: 7,
				says: {
					type: 'Journal article',
					argument: [
						say(
							'Accounts are given aloud because a written one would name who did not pay.',
							'Les comptes se rendent à voix haute, car un écrit nommerait ceux qui n’ont pas payé.'
						),
						[3, 'Accounts are read aloud, since a written one would name those who did not pay.']
					],
					sources: [
						[
							say(
								'Observation of forty Friday assemblies',
								'L’observation de quarante assemblées du vendredi'
							),
							'Fieldwork or observation',
							USED,
							[4, 'I attended forty Friday assemblies in Thiès between 2015 and 2017.']
						],
						[
							say('Ba’s interviews in Pikine', 'Les entretiens de Ba à Pikine'),
							'Interviews',
							DISCUSSED,
							[6, 'The interviews Ba is conducting in Pikine will allow a comparison.']
						]
					],
					findings: [
						[
							say(
								'Women’s contributions are announced apart, and last.',
								'Les cotisations des femmes sont annoncées à part, et en dernier.'
							),
							THEIRS,
							'',
							[9, 'Women’s contributions are always announced separately, and last.']
						],
						[
							say(
								'The number of mosques doubled in ten years in Pikine.',
								'Le nombre de mosquées a doublé en dix ans à Pikine.'
							),
							OTHERS,
							'Sylla 2015',
							[10, 'In Pikine, Sylla (2015) counted twice as many mosques as ten years earlier.']
						]
					],
					limits: []
				}
			}
		],
		grid: [
			say(
				'How does a committee account for money?',
				'Comment un comité rend-il compte de l’argent ?'
			),
			say('Moral economy', 'Économie morale'),
			['Observation'],
			['Thiès'],
			'2015–2017'
		]
	},
	{
		file: 'cisse-barry-2016.pdf',
		title: 'Femmes et cotisations : une histoire des tontines de mosquée',
		authors: ['Cissé', 'Barry'],
		year: '2016',
		key: 'cisse_femmes_2016',
		decision: 'Kept',
		tags: ['Guinea'],
		evidence: [
			{
				days: 7,
				says: {
					type: 'Journal article',
					argument: [
						say(
							'The savings groups of the 1970s taught women to run a mosque’s money.',
							'Les tontines des années 1970 ont appris aux femmes à gérer l’argent d’une mosquée.'
						),
						[
							2,
							'Les tontines des années 1970 furent, pour ces femmes, une école de la caisse commune.'
						]
					],
					sources: [
						[
							say(
								'The notebooks of five savings groups, 1971 to 1988',
								'Les cahiers de cinq tontines, de 1971 à 1988'
							),
							'Archives',
							USED,
							[5, 'Cinq cahiers de tontine, tenus de 1971 à 1988, forment le cœur du corpus.']
						],
						[
							say('Life stories of eleven treasurers', 'Les récits de vie de onze trésorières'),
							'Interviews',
							USED,
							[6, 'Onze trésorières ont raconté leur parcours.']
						]
					],
					findings: [
						[
							say(
								'Three of the five groups lent to the mosque, and were repaid.',
								'Trois des cinq tontines ont prêté à la mosquée, et ont été remboursées.'
							),
							THEIRS,
							'',
							[12, 'Trois tontines prêtèrent à la mosquée ; toutes furent remboursées.']
						]
					],
					limits: [
						[
							say(
								'The notebooks say nothing of those who left.',
								'Les cahiers ne disent rien de celles qui sont parties.'
							),
							[14, 'Nos cahiers sont muets sur celles qui ont quitté la tontine.']
						]
					]
				}
			}
		],
		grid: [
			say(
				'Where did women learn to run a mosque’s money?',
				'Où les femmes ont-elles appris à gérer l’argent d’une mosquée ?'
			),
			say('Women’s history', 'Histoire des femmes'),
			['Archives', 'Interviews'],
			['Conakry', 'Kindia'],
			'1971–1988'
		]
	},
	{
		file: 'ouattara-2022.pdf',
		title: 'Donors from abroad: what the files of a ministry show',
		authors: ['Ouattara'],
		year: '2022',
		key: 'ouattara_donors_2022',
		decision: 'Kept',
		tags: ['Côte d’Ivoire'],
		evidence: [
			{
				days: 6,
				reviewed: true,
				says: {
					type: 'Journal article',
					argument: [
						say(
							'Foreign money follows a building already begun; it does not start one.',
							'L’argent étranger suit un chantier déjà ouvert ; il n’en ouvre pas.'
						),
						[1, 'Foreign money follows a building site; it never opens one.']
					],
					sources: [
						[
							say(
								'112 building files of the ministry of the interior, 1986 to 2002',
								'112 dossiers de construction du ministère de l’Intérieur, de 1986 à 2002'
							),
							'Archives',
							USED,
							[
								3,
								'The 112 building files opened by the ministry of the interior between 1986 and 2002 were read in full.'
							]
						]
					],
					findings: [
						[
							say(
								'In 97 of the 112 files, the walls stood before any donor wrote.',
								'Dans 97 des 112 dossiers, les murs étaient debout avant la première lettre d’un donateur.'
							),
							THEIRS,
							'',
							[
								7,
								'In 97 of the 112 files, the walls were standing before the first letter from a donor.'
							]
						]
					],
					limits: [
						[
							say(
								'Buildings put up without a permit left no file.',
								'Les mosquées bâties sans permis n’ont pas laissé de dossier.'
							),
							[12, 'Mosques built without a permit are, by definition, absent from these files.']
						]
					]
				}
			}
		],
		grid: 'waiting'
	},
	{
		file: 'mensah-2014.pdf',
		title: 'Review of “The mosque and the city”',
		authors: ['Mensah'],
		year: '2014',
		key: 'mensah_review_2014',
		decision: 'Kept',
		evidence: [
			{
				days: 7,
				says: {
					type: 'Review',
					sources: [
						[
							say(
								'The colonial archives the book under review rests on',
								'Les archives coloniales sur lesquelles repose le livre recensé'
							),
							'Archives',
							DISCUSSED,
							[1, 'The book rests on the colonial archives of three countries.']
						]
					],
					findings: [
						[
							say(
								'City planning, not faith, decided where mosques stand.',
								'L’urbanisme, et non la foi, a décidé de l’emplacement des mosquées.'
							),
							OTHERS,
							say('the book under review', 'le livre recensé'),
							[2, 'Planning, the author finds, decided where mosques were to stand.']
						]
					]
				}
			}
		]
	},
	{
		file: 'toure-2019.pdf',
		title: 'Le hajj et l’État : une correspondance administrative, 1952–1958',
		authors: ['Touré'],
		year: '2019',
		key: 'toure_hajj_2019',
		decision: 'Kept',
		tags: ['Senegal'],
		evidence: [
			{
				days: 8,
				changed: true,
				says: {
					type: 'Book chapter',
					argument: [
						say(
							'The administration organised the pilgrimage to count its notables.',
							'L’administration organisait le pèlerinage pour compter ses notables.'
						),
						[2, 'Organiser le pèlerinage, c’était d’abord recenser les notables.']
					],
					sources: [
						[
							say(
								'The governor’s letters on the pilgrimage, 1952 to 1958',
								'Les lettres du gouverneur sur le pèlerinage, de 1952 à 1958'
							),
							'Archives',
							USED,
							[3, 'Deux cent dix lettres du gouverneur, de 1952 à 1958, sont conservées à Dakar.']
						]
					],
					findings: [
						[
							say(
								'A third of the pilgrims had already given for a mosque.',
								'Un tiers des pèlerins avaient déjà donné pour une mosquée.'
							),
							THEIRS,
							'',
							[9, 'Un pèlerin sur trois figure déjà parmi les donateurs d’une mosquée.']
						]
					],
					limits: []
				}
			}
		],
		grid: [
			say(
				'Why did the state organise the pilgrimage?',
				'Pourquoi l’État organisait-il le pèlerinage ?'
			),
			say('Colonial government', 'Gouvernement colonial'),
			['Archives'],
			['Dakar'],
			'1952–1958'
		]
	},
	{
		file: 'fall-2012.pdf',
		title: 'Les chantiers de mosquée dans la presse sénégalaise, 1975–1990',
		authors: ['Fall'],
		year: '2012',
		decision: 'Kept',
		tags: ['Senegal'],
		scan: 14,
		evidence: [
			{
				days: 7,
				missing: [7],
				says: {
					type: 'Journal article',
					argument: [
						say(
							'The press writes of a mosque when it opens, never while it is built.',
							'La presse parle d’une mosquée quand elle ouvre, jamais pendant le chantier.'
						),
						[1, 'La presse inaugure ; elle ne suit pas les chantiers.']
					],
					sources: [
						[
							say('Two dailies, 1975 to 1990', 'Deux quotidiens, de 1975 à 1990'),
							'Press or media',
							USED,
							[2, 'Deux quotidiens ont été dépouillés de 1975 à 1990.']
						]
					],
					findings: [
						[
							say(
								'Nine articles in ten name a donor, one in ten a mason.',
								'Neuf articles sur dix nomment un donateur, un sur dix un maçon.'
							),
							THEIRS,
							'',
							[8, 'Neuf articles sur dix nomment un donateur, un sur dix un maçon.']
						]
					],
					limits: []
				}
			}
		]
	},
	{
		file: 'sylla-2015.pdf',
		title: 'Dix ans de mosquées à Pikine : un recensement',
		authors: ['Sylla'],
		year: '2015',
		key: 'sylla_dix_2015',
		decision: 'Kept',
		tags: ['Senegal'],
		evidence: [{ days: 7, state: 'failed' }],
		grid: [
			say('How many mosques, and where?', 'Combien de mosquées, et où ?'),
			'',
			['Survey'],
			['Pikine'],
			'2004–2014'
		]
	},
	{
		file: 'keita-2010.pdf',
		title: 'Architecture de terre au Mali : un guide',
		authors: ['Keita'],
		year: '2010',
		key: 'keita_architecture_2010',
		decision: 'Set aside',
		tags: ['Mali']
	},
	{
		file: 'adeyemi-2023.pdf',
		title: 'Crowdfunding a mosque: online giving in Ibadan',
		authors: ['Adeyemi'],
		year: '2023',
		key: 'adeyemi_crowdfunding_2023',
		tags: ['Nigeria']
	}
];

const id = (kind: string, n: number) =>
	`00000000-0000-0000-0000-0000000000${kind}${n.toString(16)}`;
const text = (key: string, value: string): FieldAnswer => ({ key, value });

/** A text holding the passages an analysis rests on, a paragraph each, placed as they are. */
function textOf(passages: Passage[]): QuotedText {
	const of: Required<QuotedText> = { text: '', turns: [], pages: [] };
	for (const [page, words] of passages) {
		if (of.text) of.text += '\n\n';
		const start = chars(of.text);
		of.text += words;
		of.turns.push({ start, end: chars(of.text), speaker: null, start_ms: null, end_ms: null });
		of.pages.push(page);
	}
	return of;
}

function evidenceAnswers(
	says: Says,
	fields: Field[]
): { answers: FieldAnswer[]; text: QuotedText } {
	const passages = [
		...(says.argument ? [says.argument[1]] : []),
		...says.sources.map((s) => s[3]),
		...says.findings.map((f) => f[3]),
		...(says.limits ?? []).map((l) => l[1])
	];
	const frozen = textOf(passages);
	const quoted = (p: Passage): CitedEvidence => quoteOf(frozen, passages.indexOf(p) + 1, p[1]);
	const cited = (of: [FieldAnswer[], Passage][]): CitedValue => ({
		entries: of.map(([answers, p], i) => ({ id: i + 1, answers, evidence: [quoted(p)] })),
		left_out: 0,
		dropped: 0,
		numbered: of.length
	});
	const all: FieldAnswer[] = [
		text('type', says.type),
		{
			key: 'central_argument',
			value: cited(says.argument ? [[[text('argument', says.argument[0])], says.argument[1]]] : [])
		},
		{
			key: 'sources_and_data',
			value: cited(
				says.sources.map(([what, kind, role, p]) => [
					[text('source', what), text('kind', kind), text('role', role)],
					p
				])
			)
		},
		{
			key: 'findings',
			value: cited(
				says.findings.map(([what, whose, from, p]) => [
					[text('finding', what), text('whose', whose), text('reported_from', from)],
					p
				])
			)
		},
		{
			key: 'limitations',
			value: cited((says.limits ?? []).map(([what, p]) => [[text('limitation', what)], p]))
		}
	];
	return { answers: all.filter((x) => fields.some((f) => f.key === x.key)), text: frozen };
}

const files: SourceFile[] = PAPERS.map((p, n) => ({
	...source,
	id: id('la', n),
	path: `C:\\Articles\\${p.file}`,
	file_name: p.file,
	sha256: n.toString(16).repeat(64).slice(0, 64),
	page_count: p.scan ?? 16
}));

/** A job of the review, over the publications it was given. */
function jobOf(
	n: number,
	name: string,
	asked: Asked | null,
	version: number,
	by: typeof FLASH,
	days: number
): Job {
	const like = asked ? analysisJob : job;
	return {
		...like,
		id: id('lb', n),
		name,
		sources: files,
		setups: [
			{
				...like.setups[0],
				id: id('lc', n),
				label: by.model,
				...by,
				prompt: {
					...like.setups[0].prompt,
					...(asked
						? {
								preset_id: asked.preset_id,
								preset_name: asked.name,
								schema: { fields: asked.versions[version].fields }
							}
						: {})
				}
			}
		],
		status: 'completed',
		created_at: now - days * DAY
	};
}
const review = say('Literature review', 'État de l’art');
const texts = jobOf(0, say('Text of the articles', 'Texte des articles'), null, 0, FLASH, 45);
const jobs = {
	first: jobOf(
		1,
		say('Literature review, first try', 'État de l’art, premier essai'),
		ASKED[0],
		1,
		FLASH,
		42
	),
	carbon: jobOf(2, review, ASKED[0], 0, CARBON, 7),
	flash: jobOf(3, `${review} (Flash)`, ASKED[0], 0, FLASH, 8),
	grid: jobOf(4, say('Reading grid', 'Grille de lecture'), ASKED[1], 0, FLASH, 20)
};

/** Every reading of the publications, the newest of a document first. */
export const readings: Reading[] = PAPERS.flatMap((p, n): Reading[] => {
	const document = id('ld', n);
	const empty: QuotedText = { text: '', turns: [], pages: [] };
	const base = { document, source: files[n].id, answers: [], text: empty };
	const evidence = (p.evidence ?? []).map((r): Reading => {
		const { says, by = CARBON, days, version = 0, ...more } = r;
		void days;
		const of = version === 1 ? jobs.first : by === CARBON ? jobs.carbon : jobs.flash;
		const read = says ? evidenceAnswers(says, ASKED[0].versions[version].fields) : {};
		return { ...base, asked: 'evidence', version, job: of, ...read, ...more };
	});
	if (n === 0) {
		evidence.push({
			...base,
			asked: 'evidence',
			version: 0,
			job: evidenceJob,
			source: evidenceJob.sources[0].id,
			answers: evidencePieces[0].ai_fields
		});
	}
	const grid: Reading[] = !p.grid
		? []
		: [
				{
					...base,
					asked: 'grid',
					version: 0,
					job: jobs.grid,
					...(p.grid === 'waiting'
						? { state: 'waiting' as const }
						: {
								answers: p.grid.map((value, i) => ({ key: GRID_FIELDS[i].key, value })),
								text: textOf([[1, p.title]])
							})
				}
			];
	return [...evidence, ...grid];
});

/** What the publications are known by beside their documents. */
export const known = new Map(
	PAPERS.map((p, n) => [id('ld', n), { authors: p.authors, year: p.year, key: p.key }])
);

/** The sample project's documents, its collection and the jobs that read them, in place of the
 * mission archives. */
export function literatureProject(project: string): {
	name: string;
	description: string;
	documents: Document[];
	collection: { id: string; name: string; members: string[] };
	links: [string, string, string][];
	jobs: Job[];
} {
	const words = { Kept: say('Kept', 'Gardé'), 'Set aside': say('Set aside', 'Écarté') };
	const documents = PAPERS.map((p, n): Document => ({
		id: id('ld', n),
		project_id: project,
		title: p.title,
		source: files[n],
		created_at: now - 50 * DAY,
		tags: [...(p.decision ? [words[p.decision]] : []), ...(p.tags ?? [])],
		source_description: {}
	}));
	return {
		name: say('Who pays for the mosque?', 'Qui paie la mosquée ?'),
		description: say(
			'What has been written on the building of mosques in West Africa, and on their money.',
			'Ce qui s’est écrit sur la construction des mosquées en Afrique de l’Ouest, et sur leur argent.'
		),
		documents,
		collection: {
			id: id('le', 0),
			name: say('Articles', 'Articles'),
			members: documents.filter((_, n) => !PAPERS[n].tags?.includes('Thesis')).map((d) => d.id)
		},
		links: [
			...documents.map((d): [string, string, string] => [d.id, texts.id, d.source.id]),
			...readings
				.filter((r) => r.state !== 'waiting')
				.map((r): [string, string, string] => [r.document, r.job.id, r.source])
		],
		jobs: [texts, evidenceJob, ...Object.values(jobs)]
	};
}

/** The saved pipeline that asks the review's questions; the grid has none until one is saved. */
export const literaturePipeline = (): Pipeline => pipelineOf(jobs.carbon, review, 'pipeline-2');

function pipelineOf(of: Job, name: string, pipeline: string): Pipeline {
	const setup = of.setups[0];
	return {
		id: pipeline,
		name,
		task: 'analysis',
		setups: [
			{
				provider: setup.provider,
				model: setup.model,
				preset_id: setup.prompt.preset_id,
				label: null,
				options: setup.options
			}
		],
		settings: {
			languages: { mode: 'auto' },
			sample_pages: null,
			line_breaks: null,
			pace: 'fast'
		},
		formats: ['csv', 'json'],
		destination: { kind: 'beside_sources' },
		updated_at: now - 7 * DAY
	};
}

/** The review of a publication read by these jobs, and the pipeline one of them makes. */
export function literatureCommand(cmd: string, a: Record<string, unknown>): unknown {
	if (!literature()) return undefined;
	const of = Object.values(jobs).find((j) => j.id === (a.jobId ?? a.id));
	if (!of) return undefined;
	const read = readings.find((r) => r.job === of && r.source === a.sourceId);
	switch (cmd) {
		case 'get_job':
			return of;
		case 'job_pipeline':
			return pipelineOf(of, of.name, '');
		case 'source_pieces':
			return read
				? [
						{
							...evidencePieces[0],
							setup_id: of.setups[0].id,
							source_id: read.source,
							ai_fields: read.answers,
							reviewed: read.reviewed === true
						} satisfies PieceView
					]
				: [];
		case 'source_text':
			return read?.text.text ?? '';
		case 'cited_source':
			return {
				snapshot_id: `snapshot-${read?.source ?? ''}`,
				sha256: 'ab'.repeat(32),
				...read?.text,
				opens: [],
				changed: read?.changed
					? [quoteOf(read.text, 1, read.text.text.split('\n\n')[0]).anchor]
					: []
			};
		default:
			return undefined;
	}
}

/** Those jobs among the others. */
export function literatureListed(like: JobSummary | undefined): JobSummary[] {
	if (!literature() || !like) return [];
	return Object.values(jobs).map((j) => ({
		...like,
		id: j.id,
		name: j.name,
		task: j.task,
		pieces_total: PAPERS.length,
		pieces_finished: PAPERS.length,
		setup_count: 1,
		workflow: null
	}));
}
