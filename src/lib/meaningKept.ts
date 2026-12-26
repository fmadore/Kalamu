// What the search by meaning last showed in each project, kept while Kalamu runs: going back from
// a passage's or a quotation's review finds the question, its passages and the answer written
// from them as they were left. Nothing of it is stored; closing Kalamu forgets it.

import type { MeaningRequest } from './bindings/MeaningRequest.js';
import type { MeaningView } from './bindings/MeaningView.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import type { SearchId } from './bindings/SearchId.js';

/** A project's question and what it found. */
export interface KeptSearch {
	request: MeaningRequest;
	view: MeaningView | null;
}

/** The answer written from what a search found. */
interface KeptAnswer {
	search: SearchId;
	answer: ProjectAnswer;
}

const searches = new Map<string, KeptSearch>();
const answers = new Map<string, KeptAnswer>();

export function keptSearch(projectId: string): KeptSearch | undefined {
	return searches.get(projectId);
}

export function keepSearch(projectId: string, kept: KeptSearch): void {
	searches.set(projectId, kept);
}

/** The answer kept for the project, if it was written from what `search` found: the same question
 * asked with other filters finds other passages. */
export function keptAnswer(projectId: string, search: SearchId): ProjectAnswer | null {
	const kept = answers.get(projectId);
	return kept?.search === search ? kept.answer : null;
}

/** Keeps the answer written from what `search` found, or forgets the project's with `null`. */
export function keepAnswer(
	projectId: string,
	search: SearchId,
	answer: ProjectAnswer | null
): void {
	if (answer) answers.set(projectId, { search, answer });
	else answers.delete(projectId);
}
