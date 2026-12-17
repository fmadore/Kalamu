// What Prompts › Question sets shows of what Rust said: where the problem that keeps a set from
// being saved goes on the screen, and its sentence in the interface language. The rules that
// edit a set and check it are Rust's (`kalamu_prompts::QuestionEdit`); nothing here decides
// what a set may hold.

import type { Question } from './bindings/Question.js';
import type { QuestionProblem } from './bindings/QuestionProblem.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import type { Messages } from './i18n/index.js';

/** The part of the editor a problem is shown beside. */
export type ProblemPlace = 'name' | 'questions' | 'text' | 'key' | 'options' | 'option' | 'set';

/** Where `problem` is shown: by its reason, and whether it names a question and an option. */
export function placeOf(problem: QuestionProblem): ProblemPlace {
	switch (problem.reason) {
		case 'unnamed':
			return 'name';
		case 'no_question':
			return 'questions';
		case 'no_instructions':
			return 'text';
		case 'bad_key':
		case 'duplicate_key':
			return 'key';
		case 'option_count':
		case 'level_count':
			return 'options';
		case 'bad_option':
		case 'duplicate_option':
		case 'empty_level':
			return problem.option === undefined ? 'options' : 'option';
		case 'other':
			return problem.question === undefined ? 'set' : 'text';
	}
}

/**
 * The problem shown at `place`, for question `question` and option `option` (both from 0) when
 * the place is within one; null when the problem is shown elsewhere, or there is none.
 */
export function problemAt(
	problem: QuestionProblem | null | undefined,
	place: ProblemPlace,
	question?: number,
	option?: number
): QuestionProblem | null {
	if (!problem || placeOf(problem) !== place) return null;
	if (question !== undefined && problem.question !== question) return null;
	if (option !== undefined && problem.option !== option) return null;
	return problem;
}

/**
 * The id of the control a problem concerns, for Save to move to it once it is refused: the
 * sentence beside it is then read with it. None for a problem of the set as a whole.
 */
export function controlOf(problem: QuestionProblem): string | null {
	const question = `question-${problem.question ?? 0}`;
	switch (placeOf(problem)) {
		case 'name':
			return 'questions-name';
		case 'questions':
			return 'add-question';
		case 'text':
			return `${question}-text`;
		case 'key':
			return `${question}-key`;
		case 'options':
			return `${question}-add-option`;
		case 'option':
			return `${question}-option-${problem.option ?? 0}`;
		case 'set':
			return null;
	}
}

/** The problem's sentence: the catalog's for its reason, else the one Rust wrote. */
export function problemText(problem: QuestionProblem, m: Messages): string {
	const own = (m.questions.problems as Partial<Record<string, string>>)[problem.reason];
	return own ?? problem.sentence;
}

/** A question as "Add a question" adds it: yes or no, its text to write, its key given from the
 * text when the set is saved. */
export function blankQuestion(): Question {
	return { key: '', instructions: '', kind: { type: 'yes_no' } };
}

/** A set not yet saved, named `name`, with one blank question to start from. */
export function blankSet(name: string): SavedQuestions {
	return { id: '', name, description: '', questions: [blankQuestion()] };
}
