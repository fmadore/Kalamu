import { describe, expect, it } from 'vitest';
import type { QuestionProblem } from './bindings/QuestionProblem.js';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import { blankSet, controlOf, placeOf, problemAt, problemText } from './questionSets.js';

const problem = (
	p: Partial<QuestionProblem> & Pick<QuestionProblem, 'reason'>
): QuestionProblem => ({
	sentence: 'The sentence Rust wrote',
	...p
});

describe('a question set’s problem', () => {
	it('is shown beside what it concerns', () => {
		expect(placeOf(problem({ reason: 'unnamed' }))).toBe('name');
		expect(placeOf(problem({ reason: 'no_question' }))).toBe('questions');
		expect(placeOf(problem({ reason: 'no_instructions', question: 1 }))).toBe('text');
		expect(placeOf(problem({ reason: 'duplicate_key', question: 1 }))).toBe('key');
		expect(placeOf(problem({ reason: 'level_count', question: 0 }))).toBe('options');
		expect(placeOf(problem({ reason: 'empty_level', question: 0, option: 2 }))).toBe('option');
		expect(placeOf(problem({ reason: 'other' }))).toBe('set');
	});

	it('is found only at its own question and option', () => {
		const p = problem({ reason: 'duplicate_option', question: 1, option: 2 });
		expect(problemAt(p, 'option', 1, 2)).toBe(p);
		expect(problemAt(p, 'option', 1, 0)).toBeNull();
		expect(problemAt(p, 'option', 0, 2)).toBeNull();
		expect(problemAt(p, 'text', 1)).toBeNull();
		expect(problemAt(null, 'name')).toBeNull();
	});

	it('takes Save to the control it concerns', () => {
		expect(controlOf(problem({ reason: 'unnamed' }))).toBe('questions-name');
		expect(controlOf(problem({ reason: 'no_question' }))).toBe('add-question');
		expect(controlOf(problem({ reason: 'bad_key', question: 2 }))).toBe('question-2-key');
		expect(controlOf(problem({ reason: 'level_count', question: 1 }))).toBe(
			'question-1-add-option'
		);
		expect(controlOf(problem({ reason: 'bad_option', question: 1, option: 3 }))).toBe(
			'question-1-option-3'
		);
		expect(controlOf(problem({ reason: 'other' }))).toBeNull();
	});

	it('is said in the interface language, or in Rust’s words when the catalog has none', () => {
		expect(problemText(problem({ reason: 'unnamed' }), en)).toBe('Give the question set a name.');
		expect(problemText(problem({ reason: 'unnamed' }), fr)).toBe(
			'Donnez un nom au jeu de questions.'
		);
		expect(problemText(problem({ reason: 'other' }), fr)).toBe('The sentence Rust wrote');
	});
});

it('a new set starts with one blank yes or no question', () => {
	expect(blankSet('My questions')).toEqual({
		id: '',
		name: 'My questions',
		description: '',
		questions: [{ key: '', instructions: '', kind: { type: 'yes_no' } }]
	});
});
