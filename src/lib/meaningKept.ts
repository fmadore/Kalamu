// What the search by meaning last showed in each project, kept while Kalamu runs: going back from
// a passage's or a quotation's review finds the question, its passages and the answer written
// from them as they were left. Nothing of it is stored; closing Kalamu forgets it.

import type { MeaningRequest } from './bindings/MeaningRequest.js';
import type { MeaningView } from './bindings/MeaningView.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';

/** A project's question and what it found. */
export interface KeptSearch {
	request: MeaningRequest;
	view: MeaningView | null;
	/** The question the results listed were found for. */
	searched: string;
}

/** The answer written for a question. */
export interface KeptAnswer {
	query: string;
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

/** The answer kept for `query` in the project, if the question is the one it was written for. */
export function keptAnswer(projectId: string, query: string): ProjectAnswer | null {
	const kept = answers.get(projectId);
	return kept && kept.query === query ? kept.answer : null;
}

/** Keeps the answer written for `query`, or forgets it with `null`. */
export function keepAnswer(projectId: string, query: string, answer: ProjectAnswer | null): void {
	if (answer) answers.set(projectId, { query, answer });
	else answers.delete(projectId);
}
