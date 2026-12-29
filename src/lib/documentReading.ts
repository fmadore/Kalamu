// Which of a document's results its review opens on, and how each is named: the preferred one,
// else the one reviewed, else the only one; several that compete are offered as a choice.

import type { DocumentResult } from './bindings/DocumentResult.js';
import type { InputKind } from './bindings/InputKind.js';
import type { MeaningPassage } from './bindings/MeaningPassage.js';
import type { ResultHits } from './bindings/ResultHits.js';
import type { Messages } from './i18n/index.js';
import { IMPORTED_LABEL, shownModel } from './importedWords.js';
import { shownReading } from './shownTask.js';

/** What a set-up of a job read of one file: a document's result, or its matches in a search. */
type ReadFile = Pick<DocumentResult, 'job_id' | 'setup_id' | 'source_id' | 'file_name'>;

/** What tells a document's results apart. The file is part of it: a document merged with
 * another may hold two files of one job, read by the same set-up. */
export function resultKey(r: ReadFile): string {
	return `${r.job_id}/${r.setup_id}/${r.source_id}`;
}

/** The result's file name when `all` holds the same set-up's reading of another file of its
 * job, which nothing else tells from it; null otherwise. */
export function fileToldApart(r: ReadFile, all: ReadFile[]): string | null {
	const twin = all.some(
		(other) =>
			other.job_id === r.job_id && other.setup_id === r.setup_id && other.source_id !== r.source_id
	);
	return twin ? r.file_name : null;
}

/** A result over the matches a search found in it: its task and its set-up (or that it was
 * imported, which says both), its job when that says more, and its file when another of `all` its
 * document's differs by it alone. */
export function resultName<R extends ResultHits | MeaningPassage>(
	r: R,
	all: R[],
	m: Messages
): string {
	const job = r.job_name !== r.setup_label ? r.job_name : null;
	const read =
		r.setup_label === IMPORTED_LABEL ? [m.task.imported] : [m.task[r.task], r.setup_label];
	return [...read, job, fileToldApart(r, all)].filter(Boolean).join(' · ');
}

export type ReadingPlan =
	| { kind: 'none' }
	| { kind: 'unreviewable'; count: number }
	| { kind: 'direct'; basis: 'preferred' | 'reviewed' | 'only'; result: DocumentResult }
	| {
			kind: 'ambiguous';
			basis: 'preferred' | 'reviewed' | 'unreviewed';
			choices: DocumentResult[];
	  };

/** What the direct review strip near the heading offers: the single preferred or reviewed
 *  reading (or the sole reviewable result) with explicit identity, an explicit chooser when
 *  several candidates compete, or an honest empty state. Never changes preferences. */
export function readingOf(results: DocumentResult[]): ReadingPlan {
	if (results.length === 0) return { kind: 'none' };
	const reviewable = results.filter((r) => r.task !== 'quick_decision');
	if (reviewable.length === 0) return { kind: 'unreviewable', count: results.length };
	const preferred = reviewable.filter((r) => r.preferred);
	if (preferred.length === 1) return { kind: 'direct', basis: 'preferred', result: preferred[0] };
	if (preferred.length > 1) return { kind: 'ambiguous', basis: 'preferred', choices: preferred };
	const reviewed = reviewable.filter((r) => r.reviewed > 0);
	if (reviewed.length === 1) return { kind: 'direct', basis: 'reviewed', result: reviewed[0] };
	if (reviewed.length > 1) return { kind: 'ambiguous', basis: 'reviewed', choices: reviewed };
	if (reviewable.length === 1) return { kind: 'direct', basis: 'only', result: reviewable[0] };
	return { kind: 'ambiguous', basis: 'unreviewed', choices: reviewable };
}

/** A result's model, with its set-up's label when that says more; or that no model read it. */
export function modelIdentity(r: DocumentResult, m: Messages): string {
	if (!r.model) return shownModel(r.model, m);
	return r.setup_label && r.setup_label !== r.model ? `${r.model} (${r.setup_label})` : r.model;
}

/** How far a result was reviewed or read, when there is something to say. */
function readingProgress(r: DocumentResult, m: Messages): string | null {
	const d = m.projects.document;
	if (r.reviewed > 0) return d.reviewedSummary(r.reviewed, r.pieces, r.corrected);
	if (r.finished < r.pieces || r.failed > 0) return d.readSummary(r.finished, r.pieces, r.failed);
	return null;
}

/** The same for the one result the review opens on; a preferred one says it was not reviewed. */
export function directProgress(
	r: DocumentResult,
	basis: 'preferred' | 'reviewed' | 'only',
	m: Messages
): string | null {
	const progress = readingProgress(r, m);
	if (progress) return progress;
	return basis === 'preferred' ? m.projects.document.notReviewed : null;
}

/** A competing result of a document of `kind` in the menu: its task and model, its job when two
 * would read alike, and its file when the job is the same too. */
export function choiceLabel(
	r: DocumentResult,
	kind: InputKind,
	choices: DocumentResult[],
	m: Messages
): string {
	const model = modelIdentity(r, m);
	const duplicate = choices.some(
		(other) => other !== r && other.task === r.task && modelIdentity(other, m) === model
	);
	const parts = [m.task[shownReading(r.task, kind)], model];
	if (duplicate) parts.push(r.job_name);
	const file = fileToldApart(r, choices);
	if (file) parts.push(file);
	const progress = readingProgress(r, m);
	if (progress) parts.push(progress);
	return parts.join(' · ');
}
