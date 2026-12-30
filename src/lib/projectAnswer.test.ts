import { describe, expect, it } from 'vitest';
import type { AnswerPassage } from './bindings/AnswerPassage.js';
import type { Hit } from './bindings/Hit.js';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import { en, fr } from './i18n/index.js';
import { answerText, citedPassages, quoteFind, sentencePassages } from './projectAnswer.js';

function hit(over: Partial<Hit> = {}): Hit {
	return {
		index: 2,
		piece: { kind: 'page', number: 3 },
		term: 'Le recteur a promis',
		nth: 0,
		field: null,
		entry: null,
		entry_number: null,
		reason: false,
		before: '',
		words: 'Le recteur a promis de répondre…',
		after: '',
		marks: [],
		at_ms: null,
		reviewed: false,
		corrected: false,
		by_hand: false,
		...over
	};
}

function passage(number: number, title: string): AnswerPassage {
	return {
		number,
		document_id: `d${number}`,
		title,
		passage: {
			job_id: 'j',
			job_name: 'Lecture',
			setup_id: 's',
			setup_label: 'Modèle',
			source_id: `src${number}`,
			file_name: `${title}.pdf`,
			task: 'text_extraction',
			preferred: true,
			similarity: 0.5,
			hit: hit({ index: number })
		},
		text: 'Le recteur a promis de répondre avant la rentrée.'
	};
}

function answer(over: Partial<ProjectAnswer> = {}): ProjectAnswer {
	return {
		query: 'Pourquoi une salle ?',
		provider: 'openai',
		model: 'm',
		passages: [passage(1, 'Bulletin'), passage(2, 'Lettre'), passage(3, 'Rapport')],
		outcome: 'answered',
		answered: true,
		sentences: [
			{
				text: 'Le recteur a promis de répondre.',
				quotes: [
					{ passage: 3, quote: 'a promis de répondre', hit: hit({ term: 'a promis de', nth: 1 }) },
					{ passage: 1, quote: 'avant la rentrée', hit: hit() },
					{ passage: 3, quote: 'a promis de répondre', hit: hit() }
				]
			}
		],
		unchecked: ['Le recteur a refusé.'],
		left_out: 1,
		written_by: { provider: 'openai', model: 'm', written_at: Date.UTC(2026, 11, 30, 12) },
		cost_usd: 0.002,
		cached: false,
		...over
	};
}

describe('an answer from the passages found', () => {
	it('opens a quotation on its own words in its passage’s reading', () => {
		const a = answer();
		const q = a.sentences[0].quotes[0];
		expect(quoteFind(a.passages[2], q)).toEqual({
			query: 'a promis de',
			setupId: 's',
			index: 2,
			nth: 1,
			field: null,
			entry: null
		});
	});

	it('names each passage a sentence rests on once, in order', () => {
		expect(sentencePassages(answer().sentences[0])).toEqual([1, 3]);
		expect([...citedPassages(answer())].sort()).toEqual([1, 3]);
	});

	it('copies the sentences with their passages, and never the sentences not checked', () => {
		const text = answerText(answer(), en, 'Gemma 4 E2B');
		expect(text).toContain('Question: Pourquoi une salle ?');
		expect(text).toContain('Le recteur a promis de répondre. [1, 3]');
		expect(text).toContain('[1] Bulletin, Page 3: “avant la rentrée”');
		expect(text).toContain('[3] Rapport, Page 3: “a promis de répondre”');
		expect(text).not.toContain('Lettre');
		expect(text).not.toContain('refusé');
		expect(text).toMatch(/\nWritten by Gemma 4 E2B, [^\n]*2026\. The model read only these/);
	});

	it('copies an answer the passages do not give as said, in the interface’s language', () => {
		const text = answerText(
			answer({ outcome: 'model_said_no', answered: false, sentences: [], unchecked: [] }),
			fr,
			'Gemma 4 E2B'
		);
		expect(text).toContain('Selon Gemma 4 E2B, les passages trouvés ne répondent pas');
		expect(text).not.toContain(fr.meaningAnswer.copyPassages);
		expect(text).toMatch(/\nTexte écrit par Gemma 4 E2B, le [^\n]*2026\.$/);
	});

	it('tells an answer whose quotations all failed the check apart from the model’s no', () => {
		const text = answerText(
			answer({ outcome: 'none_checked', sentences: [], unchecked: ['Le recteur a refusé.'] }),
			en,
			'Gemma 4 E2B'
		);
		expect(text).toContain(
			'Gemma 4 E2B wrote an answer, but none of its quotations stands word for word in the passages'
		);
		expect(text).not.toContain('do not answer');
		expect(text).not.toContain('refusé');
	});
});
