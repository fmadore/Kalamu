// The pretend back end's comparison table (#675), worked out as `kalamu_projects::matrix` does
// from what the sample project holds: the readings of the invented publications (`?literature`,
// `mockLiterature.ts`), or the one analysis of the mission archives. Its choices, its filters,
// its order and the reading preferred are those asked for; nothing is written, and the files
// asked for are told to the tests. Development builds only.

import type { Field } from '../bindings/Field.js';
import type { FieldAnswer } from '../bindings/FieldAnswer.js';
import type { Job } from '../bindings/Job.js';
import type { MatrixAnalysis } from '../bindings/MatrixAnalysis.js';
import type { MatrixAsk } from '../bindings/MatrixAsk.js';
import type { MatrixCell } from '../bindings/MatrixCell.js';
import type { MatrixCounts } from '../bindings/MatrixCounts.js';
import type { MatrixPage } from '../bindings/MatrixPage.js';
import type { MatrixReading } from '../bindings/MatrixReading.js';
import type { MatrixRow } from '../bindings/MatrixRow.js';
import type { MatrixSource } from '../bindings/MatrixSource.js';
import type { MatrixState } from '../bindings/MatrixState.js';
import type { MatrixValue } from '../bindings/MatrixValue.js';
import type { Memo } from '../bindings/Memo.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import { decisionOfTags } from './mockDecided.js';
import { analysisPieces } from './mockJobs.js';
import { ASKED, known, literature, readings, type Asked, type Reading } from './mockLiterature.js';
import { documentsIn, PROJECT_ID, results } from './mockProjects.js';

declare global {
	interface Window {
		/** The files asked of a comparison table, as sent, for the tests. */
		__kalamuCompared?: ({ cmd: string } & Record<string, unknown>)[];
	}
}

const STATES: MatrixState[] = [
	'read',
	'to_choose',
	'waiting',
	'failed',
	'not_read',
	'incomplete',
	'changed',
	'earlier_version',
	'to_review',
	'reviewed'
];
const none = (): MatrixCounts => ({
	documents: 0,
	read: 0,
	to_choose: 0,
	waiting: 0,
	failed: 0,
	not_read: 0,
	incomplete: 0,
	changed: 0,
	earlier_version: 0,
	to_review: 0,
	reviewed: 0
});

/** What the mission archives' one analysis found: people, places and organisations. */
function sample(analysis: Job): { asked: Asked[]; readings: Reading[] } {
	const { prompt } = analysis.setups[0];
	const read = documentsIn({}).filter((d) => results(d.id).some((r) => r.job_id === analysis.id));
	return {
		asked: [
			{
				id: 'entities',
				preset_id: prompt.preset_id ?? '',
				name: prompt.preset_name,
				versions: [
					{
						fingerprint: 'a05e61d3',
						first_asked: analysis.created_at,
						fields: prompt.schema?.fields ?? []
					}
				]
			}
		],
		// Its two models each read it: a reading each.
		readings: read.flatMap((d) =>
			analysis.setups.map((setup, i) => ({
				document: d.id,
				asked: 'entities',
				version: 0,
				job: { ...analysis, setups: [setup] },
				source: analysis.sources[0].id,
				answers: analysisPieces[i].ai_fields,
				text: { text: '', turns: [] }
			}))
		)
	};
}

const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

const entriesOf = (value: FieldAnswer['value'] | undefined) =>
	value && typeof value === 'object' && !Array.isArray(value) ? value.entries : null;

/** Every word of an answer, and of the passages behind it. */
function wordsOf(a: FieldAnswer | undefined): string {
	if (!a) return '';
	const { value } = a;
	if (typeof value === 'string') return value;
	if (Array.isArray(value))
		return value.map((v) => (typeof v === 'string' ? v : v.map(wordsOf).join(' '))).join(' ');
	return value.entries
		.map((e) => [...e.answers.map(wordsOf), ...e.evidence.map((q) => q.quote)].join(' '))
		.join(' ');
}

const given = (a: FieldAnswer | undefined): boolean => {
	const entries = entriesOf(a?.value);
	return entries ? entries.length > 0 : wordsOf(a).trim() !== '';
};

/** The choices of a column: its own, or those of its entries' fields. */
function choicesOf(id: string, field: Field): { of: string; values: string[] }[] {
	const { kind } = field;
	if (kind.type === 'choice' || kind.type === 'choices') return [{ of: id, values: kind.values }];
	if (kind.type !== 'cited') return [];
	return kind.fields.flatMap((f) =>
		f.kind.type === 'choice' ? [{ of: `${id}.${f.key}`, values: f.kind.values }] : []
	);
}

interface Column {
	id: string;
	field: Field;
	differs: boolean;
}
interface Placed {
	asked: Asked;
	columns: Column[];
	/** The kinds its readings are of, by version then model. */
	kinds: Map<string, Reading[]>;
	readings: Map<string, { reading: MatrixReading; from: Reading | null }>;
	counts: MatrixCounts;
}

const kindOf = (r: Reading) => `${r.asked}/${r.version}/${r.job.setups[0].model}`;

function sourceOf(r: Reading, asked: Asked, preferred: boolean): MatrixSource {
	const setup = r.job.setups[0];
	return {
		job_id: r.job.id,
		setup_id: setup.id,
		source_id: r.source,
		job_name: r.job.name,
		made_at: r.job.created_at,
		provider: setup.provider,
		model: setup.model,
		version: asked.versions[r.version].fingerprint,
		reviewed: r.reviewed === true,
		preferred
	};
}

export function matrixCommand(
	cmd: string,
	a: Record<string, unknown>,
	analysis: Job,
	pipelines: () => Pipeline[],
	memos: () => Memo[]
): unknown {
	switch (cmd) {
		case 'answer_matrix':
			return page(a as never, analysis, pipelines(), memos());
		// The documents in the columns of a saved export profile (`<project> - <profile>.json`).
		case 'plugin:dialog|save': {
			const { defaultPath = '' } = (a.options ?? {}) as { defaultPath?: string };
			return literature() && defaultPath.endsWith('.json')
				? `C:\\Users\\me\\Documents\\${defaultPath}`
				: undefined;
		}
		case 'export_answer_matrix':
		case 'export_matrix_evidence':
			(window.__kalamuCompared ??= []).push({ cmd, ...a });
			return [];
		default:
			return undefined;
	}
}

function page(
	{ ask, from, most }: { ask: MatrixAsk; from: number; most: number },
	analysis: Job,
	pipelines: Pipeline[],
	memos: Memo[]
): MatrixPage {
	const mission = sample(analysis);
	const every = literature() ? { asked: ASKED, readings } : mission;
	const within =
		ask.project === PROJECT_ID ? documentsIn({ collection: ask.collection, tag: ask.tag }) : [];
	const decisionOf = (tags: string[]) => decisionOfTags(tags) ?? 'undecided';
	const n = (kind: string) => within.filter((d) => decisionOf(d.tags) === kind).length;
	const decisions = {
		all: within.length,
		kept: n('keep'),
		set_aside: n('set_aside'),
		undecided: n('undecided') + n('both')
	};
	const decision = ask.decision ?? (decisions.kept > 0 ? 'kept' : 'all');
	const selected = within.filter((d) => {
		const of = decisionOf(d.tags);
		if (decision === 'all') return true;
		if (decision === 'undecided') return of === 'undecided' || of === 'both';
		return of === (decision === 'kept' ? 'keep' : 'set_aside');
	});

	const placed = every.asked
		.map((asked) => place(asked, every.readings, selected, ask))
		.filter((p) => p.kinds.size > 0)
		.sort((x, y) => y.counts.read - x.counts.read);
	const wanted = placed.filter((p) => ask.analyses?.includes(p.asked.id));
	const shown = new Set(wanted.length > 0 ? wanted : placed.slice(0, 1));
	const columns = ask.columns ?? { kind: 'all' };
	const isShown = (id: string) =>
		columns.kind === 'all' || columns.columns.includes(id) === (columns.kind === 'only');
	const kept = { ...none(), documents: selected.length };
	for (const d of selected) {
		const said = new Set([...shown].flatMap((p) => p.readings.get(d.id)?.reading.states ?? []));
		for (const s of said) kept[s]++;
	}

	const analyses = placed.map((p): MatrixAnalysis => {
		const answers = [...p.readings.values()].flatMap((r) =>
			r.from && r.reading.states[0] === 'read' ? [r.from] : []
		);
		const of = selected.filter((d) => decisionOf(d.tags) !== 'set_aside');
		const said = (states: MatrixState[]) =>
			of
				.filter((d) => p.readings.get(d.id)?.reading.states.some((s) => states.includes(s)))
				.map((d) => d.id);
		const lacking = said(['not_read', 'failed', 'changed']);
		const newest = [...p.kinds.values()][0][0];
		const pipeline = pipelines.find((x) => x.setups.some((s) => s.preset_id === p.asked.preset_id));
		return {
			id: p.asked.id,
			preset_id: p.asked.preset_id,
			name: p.asked.name,
			job_id: newest.job.id,
			versions: p.asked.versions
				.map((v, i) => ({
					fingerprint: v.fingerprint,
					first_asked: v.first_asked,
					documents: answers.filter((r) => r.version === i).length
				}))
				.filter((_, i) => [...p.kinds.values()].flat().some((r) => r.version === i)),
			kinds: [...p.kinds].map(([id, of]) => ({
				id,
				version: p.asked.versions[of[0].version].fingerprint,
				provider: of[0].job.setups[0].provider,
				model: of[0].job.setups[0].model,
				documents: of.length,
				stands: ask.stands?.includes(id) === true
			})),
			columns: p.columns.map((c) => ({
				id: c.id,
				field: c.field,
				shown: isShown(c.id),
				differs: c.differs,
				answered: answers.filter((r) => given(r.answers.find((x) => x.key === c.field.key))).length,
				values: choicesOf(c.id, c.field).flatMap(({ of, values }) =>
					values.map((value): MatrixValue => ({
						of,
						value,
						documents: answers.filter((r) => holds(p, r, [{ of, value }])).length
					}))
				)
			})),
			counts: p.counts,
			lacking,
			outdated: said(['earlier_version']).filter((id) => !lacking.includes(id)),
			...(pipeline ? { pipeline_id: pipeline.id } : {}),
			shown: shown.has(p)
		};
	});

	const rows = selected.map((d): MatrixRow => {
		const { authors = [], year, key } = known.get(d.id) ?? {};
		return {
			document_id: d.id,
			title: d.title,
			file_name: d.source.file_name,
			authors,
			...(year ? { year } : {}),
			...(key ? { citation_key: key } : {}),
			tags: d.tags,
			...(decisionOfTags(d.tags) ? { decision: decisionOfTags(d.tags) ?? undefined } : {}),
			notes: memos.filter((m) => m.target.kind === 'document' && m.target.document_id === d.id)
				.length,
			readings: [...shown].map((p) => {
				const { reading, from: r } = p.readings.get(d.id) as {
					reading: MatrixReading;
					from: Reading;
				};
				if (reading.states[0] !== 'read') return reading;
				return {
					...reading,
					cells: p.columns.filter((c) => isShown(c.id)).map((c) => cell(r, c, p))
				};
			})
		};
	});
	const filter = ask.filter;
	const words = plain(filter?.words ?? '')
		.split(/\s+/)
		.filter(Boolean);
	const found = rows.filter((row) => {
		const heard = plain(
			[
				row.title,
				...row.authors,
				row.citation_key ?? '',
				...row.tags,
				...row.readings.flatMap((r) =>
					r.cells.map((c) => (c.kind === 'answer' ? wordsOf(c.answer) : ''))
				)
			].join(' ')
		);
		const states = new Set(row.readings.flatMap((r) => r.states));
		return (
			words.every((w) => heard.includes(w)) &&
			(!filter?.states.length || filter.states.some((s) => states.has(s))) &&
			[...shown].every((p) => {
				const mine = (filter?.answers ?? []).filter((x) => x.of.startsWith(`${p.asked.id}.`));
				if (mine.length === 0) return true;
				const at = p.readings.get(row.document_id);
				return at?.reading.states[0] === 'read' && at.from !== null && holds(p, at.from, mine);
			})
		);
	});
	const by = (row: MatrixRow) =>
		ask.order === 'author'
			? `${row.authors[0] ?? '\u{10ffff}'} ${row.year ?? ''}`
			: ask.order === 'year'
				? `${row.year ?? '\u{10ffff}'} ${row.title}`
				: row.title;
	found.sort((x, y) => by(x).localeCompare(by(y), undefined, { numeric: true }));
	return {
		decision,
		decisions,
		analyses,
		selected: selected.length,
		states: kept,
		kept: found.length,
		rows: found.slice(from, from + most)
	};
}

/** Whether a reading gives every one of these answers: two of one cited field in one entry. */
function holds(p: Placed, r: Reading, asked: { of: string; value?: string }[]): boolean {
	return p.columns.every((c) => {
		const mine = asked.filter((x) => x.of === c.id || x.of.startsWith(`${c.id}.`));
		if (mine.length === 0) return true;
		const answer = r.answers.find((x) => x.key === c.field.key);
		const entries = entriesOf(answer?.value);
		if (!entries)
			return mine.every(({ value }) => {
				if (value === undefined) return askedOf(p, r, c) && !given(answer);
				const said = answer?.value;
				return Array.isArray(said) ? (said as string[]).includes(value) : said === value;
			});
		if (mine.some((x) => x.value === undefined)) return entries.length === 0;
		return entries.some((e) =>
			mine.every(({ of, value }) =>
				e.answers.some((x) => `${c.id}.${x.key}` === of && x.value === value)
			)
		);
	});
}

const askedOf = (p: Placed, r: Reading, c: Column) =>
	p.asked.versions[r.version].fields.some((f) => f.key === c.field.key);

function cell(r: Reading, c: Column, p: Placed): MatrixCell {
	const answer = r.answers.find((x) => x.key === c.field.key);
	if (!askedOf(p, r, c)) return { kind: 'not_asked' };
	if (!answer || !given(answer)) return { kind: 'no_answer' };
	return {
		kind: 'answer',
		answer,
		...(r.corrected?.includes(c.field.key) ? { corrected: true } : {})
	};
}

/** What an analysis made of each document selected: the reading that stands, or why none. */
function place(asked: Asked, all: Reading[], selected: { id: string }[], ask: MatrixAsk): Placed {
	const mine = all.filter((r) => r.asked === asked.id);
	const chosen = new Set(selected.map((d) => d.id));
	const kinds = new Map<string, Reading[]>();
	for (const r of mine.filter((r) => chosen.has(r.document) && !r.state)) {
		kinds.set(kindOf(r), [...(kinds.get(kindOf(r)) ?? []), r]);
	}
	const readings: Placed['readings'] = new Map();
	const counts = { ...none(), documents: selected.length };
	for (const { id } of selected) {
		const of = mine.filter((r) => r.document === id);
		const read = of.filter((r) => !r.state);
		const setups = new Set(
			results(id)
				.filter((r) => r.preferred)
				.map((r) => r.setup_id)
		);
		const isPreferred = (r: Reading) => setups.has(r.job.setups[0].id);
		const source = (r: Reading) => sourceOf(r, asked, isPreferred(r));
		const one =
			read.length < 2
				? read[0]
				: (read.find(isPreferred) ??
					(ask.stands ?? []).flatMap((k) => read.filter((r) => kindOf(r) === k))[0]);
		const reading: MatrixReading = {
			states: [],
			others: read.filter((r) => r !== one).map(source),
			missing: [],
			parts_failed: [],
			changed_passages: [],
			cells: []
		};
		if (one) {
			reading.of = source(one);
			reading.read_at = one.job.created_at;
			reading.missing = one.missing ?? [];
			const first = one.answers.flatMap((x) => entriesOf(x.value) ?? [])[0];
			reading.changed_passages = one.changed && first ? [first.evidence[0].anchor] : [];
			reading.states = [
				'read',
				...(one.missing ? (['incomplete'] as const) : []),
				...(one.changed ? (['changed'] as const) : []),
				...(one.version > 0 ? (['earlier_version'] as const) : []),
				one.reviewed ? 'reviewed' : 'to_review'
			];
		} else if (read.length > 1) {
			reading.states = ['to_choose'];
		} else if (of[0]?.state) {
			reading.states = [of[0].state];
			reading.of = source(of[0]);
		} else {
			reading.states = ['not_read'];
		}
		for (const s of STATES) if (reading.states.includes(s)) counts[s]++;
		readings.set(id, { reading, from: one ?? null });
	}
	const newest = asked.versions.filter((_, i) =>
		[...kinds.values()].flat().some((r) => r.version === i)
	);
	const columns: Column[] = [];
	for (const v of newest) {
		for (const field of v.fields) {
			const had = columns.find((c) => c.field.key === field.key);
			if (!had) columns.push({ id: `${asked.id}.${field.key}`, field, differs: false });
			else if (had.field.instructions !== field.instructions) had.differs = true;
		}
	}
	return { asked, columns, kinds, readings, counts };
}
