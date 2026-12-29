// A project's reviewed selection as the interface shows it (#671): its documents under what
// becomes of each, with whose decision it carries, what a model answered (never said to be a
// decision) and what the job reads of it, in the interface's words. Which is which, the counts
// and what keeps a selection from going on are Rust's (`kalamu_shell::handoff`). Pure, so it is
// tested without the app.

import type { Catalog } from './bindings/Catalog.js';
import type { HandoffBlocker } from './bindings/HandoffBlocker.js';
import type { HandoffDocument } from './bindings/HandoffDocument.js';
import type { HandoffInput } from './bindings/HandoffInput.js';
import type { HandoffPipeline } from './bindings/HandoffPipeline.js';
import type { HandoffPreview } from './bindings/HandoffPreview.js';
import type { HandoffQuestion } from './bindings/HandoffQuestion.js';
import type { InputFrom } from './bindings/InputFrom.js';
import type { Outcome } from './bindings/Outcome.js';
import type { QuestionPicked } from './bindings/QuestionPicked.js';
import type { SinceEarlier } from './bindings/SinceEarlier.js';
import { modelNameOf, providerNameOf } from './catalogText.js';
import { saidWords } from './decisionTable.js';
import { describeError } from './errors.js';
import {
	choiceLabel,
	fieldLabel,
	formatDate,
	listNames,
	localiseFields,
	shownName,
	formatUsd,
	type Messages
} from './i18n/index.js';
import { shownModel } from './importedWords.js';
import type { SettingsTab } from './state.svelte.js';

/** What becomes of a document, in the order the lists are shown: what goes on, what needs the
 * researcher, then the rest. */
export const GROUPS = [
	'reads',
	'not_chosen',
	'cannot_read',
	'read_before',
	'undecided',
	'set_aside'
] as const;
export type Group = (typeof GROUPS)[number];

const GROUP_OF: Record<Outcome['kind'], Group> = {
	reads: 'reads',
	read_before: 'read_before',
	no_reading_chosen: 'not_chosen',
	cannot_read: 'cannot_read',
	set_aside: 'set_aside',
	undecided: 'undecided'
};

/** Where an undecided document stands among them: what waits for the researcher first. */
function waits(d: HandoffDocument): number {
	if (d.decision === 'both') return 0;
	switch (d.asked?.kind) {
		case 'answer':
		case 'decision':
			return 1;
		case 'failed':
			return 2;
		case 'waiting':
			return 3;
		case undefined:
			return 4;
	}
}

/** The documents of each group, in the project's order; of those undecided, the ones answered
 * come first. Only groups with documents. */
export function grouped(documents: HandoffDocument[]): { group: Group; of: HandoffDocument[] }[] {
	const found = new Map<Group, HandoffDocument[]>();
	for (const d of documents) {
		const group = GROUP_OF[d.outcome.kind];
		const of = found.get(group);
		if (of) of.push(d);
		else found.set(group, [d]);
	}
	return GROUPS.flatMap((group) => {
		const of = found.get(group);
		if (!of) return [];
		return [{ group, of: group === 'undecided' ? of.toSorted((a, b) => waits(a) - waits(b)) : of }];
	});
}

/** The documents kept that would stay behind (no reading chosen, or none it can read), as one
 * value: what the researcher agrees to when they go on without them. Empty when every one goes
 * on. */
export function leftBehind(documents: HandoffDocument[]): string {
	return documents
		.filter((d) => ['not_chosen', 'cannot_read'].includes(GROUP_OF[d.outcome.kind]))
		.map((d) => d.document_id)
		.join(' ');
}

/** How a document to be read differs from the last selection given to the same pipeline. */
export type Mark = 'added' | 'changed' | 'unread';

export function marksOf(since: SinceEarlier | null | undefined): Map<string, Mark> {
	const marks = new Map<string, Mark>();
	for (const id of since?.added ?? []) marks.set(id, 'added');
	for (const id of since?.changed ?? []) marks.set(id, 'changed');
	for (const id of since?.unread ?? []) marks.set(id, 'unread');
	return marks;
}

/** A question as a list's value. */
export function questionKey(q: Pick<HandoffQuestion, 'job_id' | 'setup_id' | 'key'>): string {
	return JSON.stringify([q.job_id, q.setup_id, q.key]);
}

/** What a list's value asks for: a question, or none for its empty value. */
export function pickedOf(value: string, questions: HandoffQuestion[]): QuestionPicked {
	const found = questions.find((q) => questionKey(q) === value);
	return found
		? { kind: 'named', job_id: found.job_id, setup_id: found.setup_id, key: found.key }
		: { kind: 'none' };
}

/** A question in the list, told from the same words asked of another model or another day. */
export function questionWords(q: HandoffQuestion, catalog: Catalog | null, m: Messages): string {
	const text = q.field && q.text === q.field.label ? fieldLabel(q.text, q.field.key) : q.text;
	return m.handoff.questionOf(
		text,
		modelOf(catalog, q.provider, q.model),
		formatDate(q.first_asked)
	);
}

function modelOf(catalog: Catalog | null, provider: string, model: string): string {
	return catalog ? modelNameOf(catalog, provider, model) : model;
}

/** The pipeline in a line under its name: each model with its prompt. */
export function pipelineWords(p: HandoffPipeline, catalog: Catalog | null, m: Messages): string {
	const models = p.setups.map((s) =>
		m.handoff.with(modelOf(catalog, s.provider, s.model), shownName(s.prompt_name))
	);
	return [m.task[p.task], ...models].join(' · ');
}

/** Whose decision a document carries, in words; empty when it carries none, unless it goes on
 * for having been chosen in a comparison table. */
export function decisionWords(d: HandoffDocument, m: Messages): string {
	if (!d.decision) return d.decided_by?.kind === 'named' ? m.handoff.chosenThere : '';
	const said = m.handoff.decided[d.decision];
	if (!d.decided_by) return said;
	const by = d.decided_by.kind === 'hand' ? m.handoff.byHand : m.handoff.byThresholds;
	return `${said}, ${by}`;
}

/** What came of the question for a document, in words. */
export function answerWords(
	d: HandoffDocument,
	question: HandoffQuestion | null | undefined,
	m: Messages
): string {
	const asked = d.asked;
	switch (asked?.kind) {
		case 'answer': {
			if (!question?.field) return asked.value;
			const [field] =
				localiseFields(question.preset_id, { fields: [question.field] })?.fields ?? [];
			return choiceLabel(field ?? question.field, asked.value);
		}
		case 'decision': {
			const said = saidWords(asked.said, m.decisions, m.locale.tag);
			return `${said.answer} ${said.sure}`;
		}
		case 'failed':
			return m.handoff.asked.failed;
		case 'waiting':
			return m.handoff.asked.waiting;
		case undefined:
			return question ? m.handoff.asked.none : '';
	}
}

/** Where what is read comes from, in words. */
export function fromWords(from: InputFrom, catalog: Catalog | null, m: Messages): string {
	return from.kind === 'file'
		? m.handoff.ownFile
		: m.handoff.reading(from.job_name, readingModel(from.model, catalog, m));
}

/** A reading's model by its name: a reading keeps the model's id alone, which the list gives to
 * one provider's model, or to the same model at several. An imported transcript has none. */
export function readingModel(model: string, catalog: Catalog | null, m: Messages): string {
	const known = catalog?.models.find((x) => x.id === model);
	return known ? modelOf(catalog, known.provider, model) : shownModel(model, m);
}

/** The pages or parts of a reading that were not read, in words; empty when all were. */
export function missingWords(input: HandoffInput, m: Messages): string {
	const pages = input.missing ?? [];
	return pages.length === 0 ? '' : m.handoff.notRead(pages, listNames(pages.map(String)));
}

/** Whom the pipeline sends the documents to, by name; empty when nothing leaves this computer. */
export function sendsTo(p: HandoffPipeline, catalog: Catalog | null): string[] {
	const away = new Set(p.setups.filter((s) => s.leaves).map((s) => s.provider));
	return [...away].map((id) => (catalog ? providerNameOf(catalog, id) : id));
}

/** What changed since the last selection given to the same pipeline, in a few words each;
 * empty when nothing did. */
export function sinceWords(s: SinceEarlier, m: Messages): string[] {
	const t = m.handoff;
	const said: [number, (n: number) => string][] = [
		[s.added.length, t.added],
		[s.changed.length, t.changedInputs],
		[s.unchanged.length, t.unchanged],
		[s.unread.length, t.unread],
		[s.removed.length, t.removed]
	];
	return said.filter(([n]) => n > 0).map(([n, words]) => words(n));
}

/** What keeps a selection from going on, in words, and where in Settings it is put right. */
export function blockerWords(
	b: HandoffBlocker,
	catalog: Catalog | null,
	m: Messages
): { text: string; settings: { label: string; tab: SettingsTab } | null } {
	const provider = (id: string) => (catalog ? providerNameOf(catalog, id) : id);
	switch (b.kind) {
		case 'nothing':
			return { text: m.handoff.nothing, settings: null };
		case 'no_folder':
			return { text: m.handoff.noFolder, settings: null };
		case 'kept_here': {
			const params = { project: b.project, provider: provider(b.provider) };
			return { text: describeError({ id: 'project.kept_here', params }, m), settings: null };
		}
		case 'model': {
			const model = modelOf(catalog, b.provider, b.model);
			switch (b.why) {
				case 'key_missing':
					return {
						text: m.newJob.noKey(provider(b.provider)),
						settings: { label: m.newJob.summary.openKeys, tab: 'keys' }
					};
				case 'not_downloaded':
					return {
						text: m.newJob.notDownloadedStart(model),
						settings: { label: m.newJob.openSettings, tab: 'offline' }
					};
				case 'unavailable':
					return { text: m.newJob.cannotRunHereStart(model), settings: null };
			}
		}
	}
}

/** What the job would cost, in words; null when it cannot be said, some of it having no
 * published price or a length that could not be read. */
export function costWords(p: HandoffPreview, m: Messages): string | null {
	if (p.estimate?.rows.every((row) => row.nothing_to_pay)) return m.newJob.summary.freeHere;
	return p.total_usd === null ? null : formatUsd(p.total_usd);
}
