// The pretend back end's reviewed selection (#671), worked out from the sample project as it
// stands: its decisions, given here or in the table of documents, the readings its jobs made,
// and what the sample screening answered. `?reviewed` begins with some documents kept and set
// aside, with `docs=12` one of each case: kept by thresholds, read twice with no reading
// chosen, contradicting tags. `?reviewed=again`: a selection went on last month.
// `?reviewed=changed`: something changes between what is shown and the first start.
// `?no-pipelines`: none is saved. Development builds only: the app asks Rust
// (`kalamu_shell::handoff`).

import type { DecidedBy } from '../bindings/DecidedBy.js';
import type { Document } from '../bindings/Document.js';
import type { DocumentResult } from '../bindings/DocumentResult.js';
import type { Handoff } from '../bindings/Handoff.js';
import type { HandoffAgreed } from '../bindings/HandoffAgreed.js';
import type { HandoffAsk } from '../bindings/HandoffAsk.js';
import type { HandoffCounts } from '../bindings/HandoffCounts.js';
import type { HandoffDocument } from '../bindings/HandoffDocument.js';
import type { HandoffInput } from '../bindings/HandoffInput.js';
import type { HandoffPreview } from '../bindings/HandoffPreview.js';
import type { HandoffQuestion } from '../bindings/HandoffQuestion.js';
import type { HandoffSummary } from '../bindings/HandoffSummary.js';
import type { InputFrom } from '../bindings/InputFrom.js';
import type { Job } from '../bindings/Job.js';
import type { Outcome } from '../bindings/Outcome.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { SinceEarlier } from '../bindings/SinceEarlier.js';
import { BULLETIN_TITLE, INTERVIEW_TITLE, say } from './mockNames.js';
import { decisionOfTags } from './mockDecided.js';
import { ASKED } from './mockLiterature.js';
import {
	collectionNamed,
	documentsIn,
	missingOriginal,
	PROJECT_ID,
	projectNamed,
	results,
	tagDocument
} from './mockProjects.js';
import { screeningChoices } from './mockScreening.js';

declare global {
	interface Window {
		/** The selections approved, as sent, and the manifests written, for the tests. */
		__kalamuApproved?: { pipeline: string; ask: HandoffAsk; agreed: HandoffAgreed }[];
		__kalamuManifests?: { id: string; path: string }[];
	}
}

const query = () => new URLSearchParams(location.search);
const DAY = 86_400_000;
const EARLIER = '00000000-0000-0000-0000-0000000000h1';
const EARLIER_JOB = '00000000-0000-0000-0000-0000000000h2';
const SORT = '00000000-0000-0000-0000-0000000000h3';
const TEXTS = ['text_extraction', 'text_correction', 'audio_transcription'];

/** The documents whose decision came from the thresholds, until one is given by hand. */
const byThresholds = new Set<string>();
/** What went on, the last one first. */
const records: Handoff[] = [];
let ready = false;
/** Raised when something changed behind the page's back (`?reviewed=changed`). */
let turned = false;

/** The decisions the sample selection begins with, and last month's when one went on. */
function begin(pipelines: Pipeline[]): void {
	if (ready) return;
	ready = true;
	if (!query().has('reviewed')) return;
	const kept = say('Kept', 'Gardé');
	const aside = say('Set aside', 'Écarté');
	const all = documentsIn({});
	const of = (title: string) => all.find((d) => d.title === title)?.id ?? '';
	const papers = all.filter((d) => d.title.startsWith('journal-')).map((d) => d.id);
	tagDocument(of(BULLETIN_TITLE), kept);
	tagDocument(of(INTERVIEW_TITLE), kept);
	tagDocument(of('lettre-1912-pere-eric'), aside);
	byThresholds.add(of(BULLETIN_TITLE));
	for (const id of papers.slice(0, 2)) tagDocument(id, kept);
	for (const id of papers.slice(2, 4)) tagDocument(id, aside);
	for (const id of papers.slice(1, 4)) byThresholds.add(id);
	if (papers[4]) {
		tagDocument(papers[4], kept);
		tagDocument(papers[4], aside);
	}
	const analysis = pipelines.find((p) => p.task === 'analysis');
	if (query().get('reviewed') === 'again' && analysis) records.push(earlier(analysis));
}

const reading = (r: DocumentResult): InputFrom => ({
	kind: 'reading',
	job_id: r.job_id,
	setup_id: r.setup_id,
	source_id: r.source_id,
	job_name: r.job_name,
	task: r.task,
	model: r.model
});

const input = (d: Document, from: InputFrom): HandoffInput => ({
	from,
	file_name: from.kind === 'file' ? d.source.file_name : `${d.title}.txt`,
	sha256: (from.kind === 'file' ? 'f' : 'a').repeat(64),
	// The interview's second minute was never read.
	...(d.title === INTERVIEW_TITLE && from.kind === 'reading' ? { missing: [2] } : {})
});

/** What a document kept gives the pipeline, or why nothing. */
function given(d: Document, ask: HandoffAsk, task: string): Outcome {
	const files = task === 'text_extraction' || ask.reads === 'files';
	const id = `source-${d.id}`;
	if (files) {
		if (d.source.kind === 'audio' && task === 'text_extraction')
			return { kind: 'cannot_read', why: 'other_kind' };
		return missingOriginal(d)
			? { kind: 'cannot_read', why: 'file_missing' }
			: { kind: 'reads', source_id: id, input: input(d, { kind: 'file' }) };
	}
	const read = results(d.id).filter((r) => TEXTS.includes(r.task));
	const one = read.length === 1 ? read[0] : read.find((r) => r.preferred);
	if (one) return { kind: 'reads', source_id: id, input: input(d, reading(one)) };
	return read.length > 1
		? { kind: 'no_reading_chosen', readings: read.map(reading) }
		: { kind: 'cannot_read', why: 'no_text' };
}

/** What the last selection gave to the same pipeline, unchanged: the bulletin. */
function before(d: Document, outcome: Outcome, ask: HandoffAsk): Outcome {
	const again = records.length > 0 && d.title === BULLETIN_TITLE && !ask.again;
	return again && outcome.kind === 'reads'
		? {
				kind: 'read_before',
				job_id: EARLIER_JOB,
				source_id: outcome.source_id,
				input: outcome.input
			}
		: outcome;
}

function documentsOf(
	ask: HandoffAsk,
	task: string,
	question: HandoffQuestion | null
): HandoffDocument[] {
	const answers = screeningChoices(documentsIn({}))[0]?.answers ?? [];
	const named = ask.documents;
	return documentsIn({ collection: ask.collection, ids: named }).map((d) => {
		const decision = decisionOfTags(d.tags);
		const said = question ? answers.find((x) => x.document === d.id) : undefined;
		const by: DecidedBy = byThresholds.has(d.id)
			? { kind: 'sort', memo_id: SORT }
			: { kind: 'hand' };
		// One the researcher names goes on without being decided; one set aside never does.
		const chosen = named !== undefined && decision === null;
		const outcome: Outcome =
			decision === 'keep' || chosen
				? before(d, given(d, ask, task), ask)
				: { kind: decision === 'set_aside' ? 'set_aside' : 'undecided' };
		return {
			document_id: d.id,
			title: d.title,
			file_name: d.source.file_name,
			sha256: 'f'.repeat(64),
			...(decision ? { decision } : {}),
			...(decision && decision !== 'both' ? { decided_by: by } : {}),
			...(chosen ? { decided_by: { kind: 'named' as const } } : {}),
			...(said ? { asked: { kind: 'answer', job_id: said.job_id, value: said.value } } : {}),
			...(said && d.title === INTERVIEW_TITLE ? { changed: true } : {}),
			outcome
		};
	});
}

function counts(of: HandoffDocument[]): HandoffCounts {
	const n = (test: (d: HandoffDocument) => boolean) => of.filter(test).length;
	const hand = (d: HandoffDocument) => d.decided_by?.kind === 'hand';
	const is = (kind: Outcome['kind']) => (d: HandoffDocument) => d.outcome.kind === kind;
	return {
		documents: of.length,
		kept: n((d) => d.decision === 'keep' || d.decided_by?.kind === 'named'),
		kept_by_hand: n((d) => d.decision === 'keep' && hand(d)),
		set_aside: n(is('set_aside')),
		set_aside_by_hand: n((d) => is('set_aside')(d) && hand(d)),
		undecided: n(is('undecided')),
		suggested: n((d) => is('undecided')(d) && d.asked?.kind === 'answer'),
		named: n((d) => d.decided_by?.kind === 'named'),
		contradictory: n((d) => d.decision === 'both'),
		reads: n(is('reads')),
		read_before: n(is('read_before')),
		not_chosen: n(is('no_reading_chosen')),
		cannot_read: n(is('cannot_read')),
		question_failed: 0,
		changed: n((d) => d.changed === true)
	};
}

function questions(): HandoffQuestion[] {
	return screeningChoices(documentsIn({})).map((c) => ({
		job_id: c.job_id,
		setup_id: c.setup_id,
		key: c.field.key,
		job_name: c.job_name,
		task: 'analysis',
		text: c.question ?? c.field.label,
		provider: c.provider,
		model: c.model,
		version: c.prompt,
		first_asked: c.first_asked,
		field: c.field,
		...(c.preset_id ? { preset_id: c.preset_id } : {})
	}));
}

/** Compared with last month's: the letters are new, one document left, one was read again. */
function since(of: HandoffDocument[]): SinceEarlier {
	const reads = of.filter((d) => d.outcome.kind === 'reads');
	const changed = reads.filter((d) => d.title === INTERVIEW_TITLE).map((d) => d.document_id);
	return {
		handoff_id: EARLIER,
		approved_at: records[0].approved_at,
		job_id: EARLIER_JOB,
		job_name: records[0].job_name,
		pipeline_changed: false,
		added: reads.filter((d) => !changed.includes(d.document_id)).map((d) => d.document_id),
		changed,
		unchanged: of.filter((d) => d.outcome.kind === 'read_before').map((d) => d.document_id),
		unread: [],
		removed: of
			.filter((d) => d.title === 'lettre-1912-pere-eric')
			.map((d) => ({ document_id: d.document_id, title: d.title, why: 'set_aside' }))
	};
}

function preview(pipeline: Pipeline, ask: HandoffAsk): HandoffPreview {
	const asked = questions();
	const question = ask.question.kind === 'none' ? null : (asked[0] ?? null);
	const documents = documentsOf(ask, pipeline.task, question);
	const n = counts(documents);
	const { name, kept } = projectNamed(PROJECT_ID);
	const price = n.reads * 0.0123;
	const row = {
		provider: 'gemini',
		model: 'gemini-3.8-flash',
		pages: n.reads * 3,
		estimate: { usd: price, economy_usd: null },
		merge: false,
		nothing_to_pay: false
	};
	return {
		digest: JSON.stringify([
			pipeline.id,
			ask.collection,
			ask.documents,
			ask.reads,
			documents,
			turned
		]),
		project_id: PROJECT_ID,
		project_name: name,
		...(ask.collection
			? { collection: { id: ask.collection, name: collectionNamed(ask.collection) } }
			: {}),
		reads: pipeline.task === 'text_extraction' ? 'files' : (ask.reads ?? 'texts'),
		offered: pipeline.task === 'text_extraction' ? ['files'] : ['texts', 'files'],
		questions: asked,
		...(question ? { question } : {}),
		sorts: documents.some((d) => d.decided_by?.kind === 'sort')
			? [
					{
						memo_id: SORT,
						job_id: asked[0]?.job_id ?? '',
						applied_at: Date.now() - 3 * DAY,
						title: say('Thresholds: Does it name a person?', 'Seuils : nomme-t-il une personne ?'),
						text: say(
							'Kept at or above 80 %, set aside below 20 %: 3 kept, 2 set aside, 4 to check.',
							'Gardés à partir de 80 %, écartés sous 20 % : 3 gardés, 2 écartés, 4 à vérifier.'
						)
					}
				]
			: [],
		pipeline: {
			id: pipeline.id,
			name: pipeline.name,
			task: pipeline.task,
			saved_at: pipeline.updated_at,
			version: 'b'.repeat(64),
			setups: pipeline.setups.map((s) => ({
				provider: s.provider,
				model: s.model,
				prompt_name:
					ASKED.find((x) => x.preset_id === s.preset_id)?.name ??
					(s.preset_id === 'analysis.entities'
						? 'People, places and organisations'
						: 'Printed or typed document'),
				prompt: 'c'.repeat(64),
				leaves: s.provider !== 'tesseract'
			}))
		},
		counts: n,
		documents,
		...(records[0]?.pipeline.id === pipeline.id ? { since: since(documents) } : {}),
		...(n.reads > 0
			? { estimate: { rows: [row], total_usd: price, total_economy_usd: null } }
			: {}),
		total_usd: n.reads > 0 ? price : null,
		sent_first: documents.filter(
			(d) => d.outcome.kind === 'reads' && d.outcome.input.from.kind === 'file'
		).length,
		beside: [],
		blockers: [
			...(n.reads === 0 ? [{ kind: 'nothing' as const }] : []),
			...(kept ? [{ kind: 'kept_here' as const, project: name, provider: 'gemini' }] : [])
		]
	};
}

function recordOf(p: HandoffPreview, id: string, job: string, name: string, at: number): Handoff {
	return {
		id,
		project_id: p.project_id,
		approved_at: at,
		job_id: job,
		job_name: name,
		collection: p.collection ?? null,
		reads: p.reads,
		question: p.question ?? null,
		sorts: p.sorts,
		pipeline: p.pipeline,
		earlier: null,
		documents: p.documents
	};
}

/** Last month's selection, to the pipeline that analyses: its job was deleted since. */
function earlier(pipeline: Pipeline): Handoff {
	const p = preview(pipeline, {
		project: PROJECT_ID,
		question: { kind: 'suggested' },
		again: true
	});
	return recordOf(p, EARLIER, EARLIER_JOB, p.pipeline.name, Date.now() - 30 * DAY);
}

const summaryOf = (h: Handoff): HandoffSummary => ({
	id: h.id,
	project_id: h.project_id,
	approved_at: h.approved_at,
	job_id: h.job_id,
	job_name: h.job_name,
	collection: h.collection,
	reads: h.reads,
	pipeline_id: h.pipeline.id,
	pipeline_name: h.pipeline.name,
	...(h.named ? { named: true } : {}),
	counts: counts(h.documents)
});

/** Answers a command of the reviewed selection, or `undefined` for any other. `pipelines` are
 * those saved, and `made` stands for the job made. */
export function handoffCommand(
	cmd: string,
	a: Record<string, unknown>,
	pipelines: () => Pipeline[],
	made: Job
): unknown {
	if (cmd === 'list_pipelines') return query().has('no-pipelines') ? [] : undefined;
	begin(pipelines());
	const pipeline = () => {
		const found = pipelines().find((p) => p.id === a.pipeline);
		if (!found) throw { id: 'prompt.not_found', detail: '' };
		return found;
	};
	switch (cmd) {
		case 'decide_documents':
			// By hand from now on, whatever the thresholds had said; the project gives the tag.
			for (const id of a.ids as string[]) byThresholds.delete(id);
			return undefined;
		case 'handoff_preview':
			return preview(pipeline(), a.ask as HandoffAsk);
		case 'approve_handoff': {
			const ask = a.ask as HandoffAsk;
			const agreed = a.agreed as HandoffAgreed;
			window.__kalamuApproved = [
				...(window.__kalamuApproved ?? []),
				{ pipeline: String(a.pipeline), ask, agreed }
			];
			if (query().get('reviewed') === 'changed' && !turned) {
				turned = true;
				tagDocument(
					documentsIn({}).find((d) => d.title === 'lettre-gouverneur-1956')?.id ?? '',
					say('Kept', 'Gardé')
				);
			}
			const now = preview(pipeline(), ask);
			if (now.digest !== agreed.digest) return { kind: 'changed', preview: now };
			const id = `00000000-0000-0000-0000-0000000001h${records.length}`;
			records.unshift({
				...recordOf(now, id, made.id, agreed.name ?? now.pipeline.name, Date.now()),
				...(ask.documents ? { named: true } : {})
			});
			return { kind: 'made', job: made, total_usd: now.total_usd, handoff: id };
		}
		case 'handoffs':
			return a.project === PROJECT_ID ? records.map(summaryOf) : [];
		case 'handoff':
			return records.find((r) => r.id === a.id);
		case 'handoff_of_job': {
			const found = records.find((r) => r.job_id === a.job);
			return found ? summaryOf(found) : null;
		}
		case 'plugin:dialog|save':
			// Where the manifest goes; every other save keeps the browser's answer.
			return / - s[eé]lection/.test(JSON.stringify(a))
				? 'C:\\Users\\me\\Documents\\selection.json'
				: undefined;
		case 'export_handoff':
			window.__kalamuManifests = [
				...(window.__kalamuManifests ?? []),
				{ id: String(a.id), path: String(a.path) }
			];
			return [];
		default:
			return undefined;
	}
}
