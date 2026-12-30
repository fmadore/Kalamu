// An answer written from the passages a search by meaning found (#323), as the interface shows
// and copies it: where a quotation opens the review, the passages a sentence rests on, and the
// answer as plain text with its numbered passages. The passages, the call and the check of each
// quotation are Rust's (`kalamu_core::project_answer`, `kalamu-engine`). Pure, so it is tested
// without the app.

import type { AnswerPassage } from './bindings/AnswerPassage.js';
import type { AnswerQuote } from './bindings/AnswerQuote.js';
import type { AnswerSentence } from './bindings/AnswerSentence.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import type { Messages } from './i18n/index.js';
import { hitPlace } from './projectSearch.js';
import type { ReviewFind } from './state.svelte.js';
import { writtenBy } from './writtenBy.js';

/** What the review opens at for a quotation: its passage's piece, and its own words among
 * those the review's search finds there. */
export function quoteFind(passage: AnswerPassage, quote: AnswerQuote): ReviewFind {
	return {
		query: quote.hit.term,
		setupId: passage.passage.setup_id,
		index: quote.hit.index,
		nth: quote.hit.nth,
		field: null,
		entry: null
	};
}

/** The passages a sentence rests on, each once, in their order. */
export function sentencePassages(sentence: AnswerSentence): number[] {
	return [...new Set(sentence.quotes.map((q) => q.passage))].sort((a, b) => a - b);
}

/** The passages a checked sentence cites, each once, in their order: those beneath the answer
 * that nothing cites are still listed, as they were sent. */
export function citedPassages(answer: ProjectAnswer): Set<number> {
	return new Set(answer.sentences.flatMap(sentencePassages));
}

/** The answer as plain text, to copy: the question, each sentence with its passages' numbers,
 * then the passages it cites with their document, place and words, and who wrote it (`model` is
 * the model's name). Sentences that could not be checked are left out, as they are not part of
 * the answer; with none shown, what the engine says the answer came to. */
export function answerText(answer: ProjectAnswer, m: Messages, model: string): string {
	const t = m.meaningAnswer;
	const lines = [t.copyQuestion(answer.query), ''];
	if (answer.outcome !== 'answered') {
		lines.push(answer.outcome === 'model_said_no' ? t.notAnswered(model) : t.noneChecked(model));
		lines.push('', writtenBy(answer.written_by, model, m));
		return lines.join('\n');
	}
	for (const s of answer.sentences) lines.push(`${s.text} [${sentencePassages(s).join(', ')}]`);
	const cited = citedPassages(answer);
	lines.push('', t.copyPassages);
	for (const p of answer.passages.filter((p) => cited.has(p.number))) {
		const quotes = answer.sentences
			.flatMap((s) => s.quotes)
			.filter((q) => q.passage === p.number)
			.map((q) => `“${q.quote}”`);
		lines.push(
			`[${p.number}] ${p.title}, ${hitPlace(p.passage.hit, m)}${m.common.colon} ${[...new Set(quotes)].join(' … ')}`
		);
	}
	lines.push('', `${writtenBy(answer.written_by, model, m)} ${t.copyNote}`);
	return lines.join('\n');
}
