// The passages the sample bulletin shares with the project's newspapers (#672), for the browser
// preview: an article one of them printed shorter and under another title, one another quotes, and
// a notice of the authorities in all the others, already said to be boilerplate. `&docs=8` gives
// the project four newspapers; without any, its letters stand in for them; `&reread` has one of
// the two texts read otherwise since that was said. A document asked about from the other side
// shows the same passages the other way round. Development builds only.

import type { DecidedReuse } from '../bindings/DecidedReuse.js';
import type { ReadDocument } from '../bindings/ReadDocument.js';
import type { ReusedPassage } from '../bindings/ReusedPassage.js';
import type { ReuseMark } from '../bindings/ReuseMark.js';
import type { ReusePlace } from '../bindings/ReusePlace.js';
import type { ReuseReport } from '../bindings/ReuseReport.js';
import type { ReuseRequest } from '../bindings/ReuseRequest.js';
import type { ReuseSaid } from '../bindings/ReuseSaid.js';
import type { ReuseStretch } from '../bindings/ReuseStretch.js';
import { folded } from '../search.js';
import { audioJob, job } from './mockJobs.js';
import { BULLETIN_TITLE, say } from './mockNames.js';
import { DOCUMENT_ID, documentsIn, PROJECT_ID, projectNamed } from './mockProjects.js';

const reread =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('reread');
const INTERVIEW_ID = '00000000-0000-0000-0000-0000000000d2';
/** The words Kalamu asks for in common when none are chosen, and the fewest it takes. */
const USUAL = 25;
const LEAST = 8;

const same = (words: string): ReuseStretch => ({ kind: 'same', own: words, other: words });
const near = (own: string, other: string): ReuseStretch => ({ kind: 'near', own, other });
const changed = (own: string, other: string): ReuseStretch => ({ kind: 'changed', own, other });
const count = (text: string) => text.match(/[\p{L}\p{N}]+/gu)?.length ?? 0;

/** A passage as the bulletin and a newspaper write it, with the words round it in each. */
interface Shared {
	stretches: ReuseStretch[];
	/** The first words, as the review finds them. */
	words: string;
	own: Partial<ReusePlace>;
	other: Partial<ReusePlace>;
}

const PRINTED: Shared = {
	stretches: [
		same(
			"Le Gouverneur général a reçu les délégués de la Mission catholique et de l'Union culturelle musulmane. L'entretien, qui s'est"
		),
		changed('prolongé', 'poursuivi'),
		same("plus d'une heure, a porté sur l'enseignement dans les écoles de brousse"),
		changed("et sur l'organisation du prochain pèlerinage.", ''),
		same('Les délégués ont remis au Gouverneur un mémoire signé par les notables de plusieurs'),
		near('cercles,', 'cerdes,'),
		same("demandant l'ouverture de classes du soir pour les adultes.")
	],
	words: 'Le Gouverneur général a reçu',
	own: {
		before: 'Réception au Gouvernement général Dakar, le 5 mai 1957',
		after: 'Une réunion à Bamako La réunion tenue à la mosquée de Bamako a rassemblé'
	},
	other: {
		before: 'DES ÉCOLES DU SOIR POUR LES ADULTES ? On nous écrit de Dakar :',
		after: 'Nous publierons ce mémoire dans un prochain numéro.',
		to_end: true,
		of: 118
	}
};

const QUOTED: Shared = {
	stretches: [
		same('La réunion tenue à la mosquée de Bamako a rassemblé plus de'),
		changed('trois', 'deux'),
		same(
			"cents fidèles autour de l'imam. Après la prière, l'assemblée a désigné une commission chargée de recueillir les cotisations pour la réfection du"
		),
		changed('marché.', 'minaret')
	],
	words: 'La réunion tenue à la mosquée',
	own: {
		before: 'demandant l’ouverture de classes du soir pour les adultes. Une réunion à Bamako',
		after: 'Le commandant de cercle assistait à la séance.'
	},
	other: {
		before: 'La presse de l’année dernière en parlait déjà :',
		after: 'Le minaret est achevé depuis un mois.',
		quoted: true,
		of: 640
	}
};

const NOTICE: Shared = {
	stretches: [
		same(
			"Le commandant de cercle assistait à la séance. Il a rappelé que les associations doivent déposer leurs statuts auprès de l'administration avant la fin du mois."
		)
	],
	words: 'Le commandant de cercle assistait',
	own: { before: 'les cotisations pour la réfection du marché.', after: '', to_end: true },
	other: {
		before: 'NOUVELLES DES CERCLES',
		after: 'Le marché se tiendra désormais le jeudi.',
		of: 903
	}
};

/** What was said of the passages, by their ids; the notice in one newspaper from the start. */
const said = new Map<string, { said: ReuseSaid; mark: ReuseMark }>();
let marks = 0;

/** Every passage the bulletin shares, one for each newspaper. */
function shared(): ReusedPassage[] {
	const all = documentsIn({}).filter((d) => d.id !== DOCUMENT_ID && d.id !== INTERVIEW_ID);
	const papers = all.filter((d) => d.title.startsWith('journal'));
	const others = papers.length > 0 ? papers : all;
	return others.map((d, i) => {
		const { stretches, words, own, other } = [PRINTED, QUOTED][i] ?? NOTICE;
		const of = (kinds: string[], side: 'own' | 'other') =>
			stretches.reduce((n, s) => n + (kinds.includes(s.kind) ? count(s[side]) : 0), 0);
		const alike = of(['same'], 'own');
		const place = (over: Partial<ReusePlace>, id: string, title: string): ReusePlace => {
			const total = over.of ?? 132;
			return {
				document_id: id,
				title,
				date: say('May 1957', 'mai 1957'),
				citation_key: null,
				job_id: job.id,
				setup_id: job.setups[1].id,
				source_id: job.sources[0].id,
				index: 0,
				piece: { kind: 'page', number: 1 },
				last_index: 0,
				last_piece: { kind: 'page', number: 1 },
				start: 0,
				end: 0,
				at_ms: null,
				words,
				nth: 0,
				reviewed: false,
				before: '',
				after: '',
				from_start: false,
				to_end: false,
				quoted: false,
				...over,
				of: total,
				share: Math.round((alike / total) * 100)
			};
		};
		const [index, last] = i === 0 ? [2, 3] : [0, 0];
		return {
			id: `passage-${i}`,
			own: place(
				{ ...own, from_start: stretches === PRINTED.stretches },
				DOCUMENT_ID,
				BULLETIN_TITLE
			),
			other: place(
				{
					...other,
					date: say('January 1958', 'janvier 1958'),
					index,
					piece: { kind: 'page', number: index + 1 },
					last_index: last,
					last_piece: { kind: 'page', number: last + 1 }
				},
				d.id,
				d.title
			),
			shared: alike,
			near: of(['near'], 'own'),
			longest: Math.max(...stretches.map((s) => (s.kind === 'same' ? count(s.own) : 0))),
			also_in: stretches === NOTICE.stretches ? others.length - 3 : 0,
			known_boilerplate: false,
			stretches,
			mark: null
		};
	});
}

/** The same passage, asked about from its other document. */
const reversed = (p: ReusedPassage): ReusedPassage => ({
	...p,
	own: p.other,
	other: p.own,
	stretches: p.stretches.map((s) => ({ kind: s.kind, own: s.other, other: s.own }))
});

/** Says of one newspaper's notice that it is boilerplate, once, before anything is asked. */
function seed(passages: ReusedPassage[]): void {
	const notice = passages.find((p) => p.stretches === NOTICE.stretches);
	if (!notice || marks > 0) return;
	keep({ passage: notice, task: null, verdict: 'boilerplate', note: say('A notice', 'Un avis') });
	const first = said.get(notice.id);
	if (first) first.mark.changed = reread;
}

function keep(what: ReuseSaid): ReuseMark | null {
	marks += 1;
	const { passage, verdict, note } = what;
	if (!verdict) {
		said.delete(passage.id);
		return null;
	}
	const mark = {
		id: `00000000-0000-0000-0000-0000000d${String(marks).padStart(4, '0')}`,
		verdict,
		note,
		decided_at: Date.now(),
		changed: false
	};
	said.set(passage.id, { said: what, mark });
	return mark;
}

function reused(request: ReuseRequest): ReuseReport {
	const asked = documentsIn({ ids: [request.document] })[0];
	const mine = shared();
	seed(mine);
	const bulletin = request.document === DOCUMENT_ID;
	if (!bulletin && !mine.some((p) => p.other.document_id === asked?.id)) {
		if (asked?.id !== INTERVIEW_ID) throw { id: 'reuse.no_text' };
	}
	for (const date of [request.scope.from, request.scope.to]) {
		if (date && !/\d{4}/.test(date)) throw { id: 'search.date', params: { date } };
	}
	const words = request.passage === null ? null : count(request.passage);
	const usual = words !== null && words < 2 * USUAL ? Math.floor(words / 2) : USUAL;
	const least = Math.max(LEAST, request.least ?? usual);
	if (words !== null && words < least) {
		throw { id: 'reuse.passage_short', params: { words: String(words), least: String(least) } };
	}
	const looked = documentsIn({ collection: request.scope.collection, tag: request.scope.tag });
	const passage = folded(request.passage ?? '');
	const boilerplate = [...said.values()].filter((s) => s.mark.verdict === 'boilerplate');
	const passages = mine
		.map((p) => (bulletin ? p : reversed(p)))
		.filter((p) => p.own.document_id === request.document)
		.filter((p) => looked.some((d) => d.id === p.other.document_id))
		.filter((p) => p.shared + p.near >= least)
		.filter((p) => passage === '' || p.stretches.some((s) => alike(folded(s.own), passage)))
		.map((p) => (request.passage === null ? p : only(p, request.passage)))
		.map((p) => ({
			...p,
			mark: said.get(p.id)?.mark ?? null,
			known_boilerplate: boilerplate.some((b) => b.said.passage.own.words === p.own.words)
		}))
		.sort((a, b) => Number(a.known_boilerplate) - Number(b.known_boilerplate));
	const has = (p: ReusedPassage, id: string) =>
		[p.own, p.other].some((at) => at.document_id === id);
	const read = looked.filter((d) => mine.some((p) => has(p, d.id))).length;
	return {
		document_id: request.document,
		title: asked?.title ?? '',
		words: words ?? 132,
		passages,
		found: passages.length,
		documents: new Set(passages.map((p) => p.other.document_id)).size,
		least,
		gap: 15,
		coverage: {
			documents: looked.length,
			undated: request.scope.from || request.scope.to ? looked.length - read : 0,
			read,
			without_text: request.scope.from || request.scope.to ? 0 : looked.length - read,
			undecided: [],
			pieces_unread: 0
		}
	};
}

/** What a passage has of the words asked about alone, taken as the same in both. */
function only(p: ReusedPassage, asked: string): ReusedPassage {
	const words = count(asked);
	return {
		...p,
		stretches: [same(asked)],
		shared: words,
		near: 0,
		longest: words,
		own: { ...p.own, of: words, share: 100 },
		other: { ...p.other, share: Math.round((words / p.other.of) * 100) }
	};
}

/** One holds the other, or the first words of it. */
function alike(a: string, b: string): boolean {
	const start = (s: string) => s.split(' ').slice(0, 6).join(' ');
	return a.includes(start(b)) || b.includes(start(a));
}

function decisions(): DecidedReuse[] {
	seed(shared());
	const text = (p: ReusedPassage, side: 'own' | 'other') => {
		const { document_id, job_id, setup_id, source_id, index, piece, last_index, last_piece } =
			p[side];
		const words = p.stretches
			.map((s) => s[side])
			.filter(Boolean)
			.join(' ');
		const place = {
			document_id,
			job_id,
			setup_id,
			source_id,
			index,
			piece,
			last_index,
			last_piece
		};
		return { ...place, start: 0, end: words.length, text: words };
	};
	const source = ({ title, date, citation_key }: ReusePlace) => ({ title, date, citation_key });
	return [...said.values()].map(({ said: { passage: p, task }, mark }) => ({
		decision: {
			id: mark.id,
			project_id: PROJECT_ID,
			verdict: mark.verdict,
			note: mark.note,
			task,
			own: text(p, 'own'),
			other: text(p, 'other'),
			shared: p.shared,
			near: p.near,
			decided_at: mark.decided_at
		},
		own: source(p.own),
		other: source(p.other),
		changed: mark.changed
	}));
}

/** The document of the project a job's file is, for the two jobs that read a text. */
function documentsRead(of: string): ReadDocument[] {
	const id = of === job.id ? DOCUMENT_ID : of === audioJob.id ? INTERVIEW_ID : null;
	return documentsIn({ ids: id ? [id] : [] }).map((d) => ({
		document_id: d.id,
		project_id: PROJECT_ID,
		project: projectNamed(PROJECT_ID).name,
		task: null
	}));
}

export function reuseCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'project_reused':
			return reused(a.request as ReuseRequest);
		case 'say_reused':
			return keep(a.said as ReuseSaid);
		case 'reuse_decisions':
			return decisions();
		case 'documents_read':
			return documentsRead(String(a.job));
		case 'export_reused':
		case 'export_reuse_decisions':
			return [];
	}
	return undefined;
}
