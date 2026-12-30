import { describe, expect, it } from 'vitest';
import type { Group } from './bindings/Group.js';
import type { Question } from './bindings/Question.js';
import type { SortedFile } from './bindings/SortedFile.js';
import {
	answersOf,
	count,
	firstLine,
	freeAnswer,
	moved,
	nextQuestion,
	roundTo,
	shownPlaces,
	sortAsked,
	startedAgain,
	startingThresholds,
	startQuestion,
	thresholdRange,
	thresholdText,
	valueText,
	type SortQuestion
} from './decisionSort.js';
import { en } from './i18n/en/index.js';
import type { Messages } from './i18n/index.js';

const m = en as unknown as Messages;

const yesNo: Question = {
	key: 'handwritten',
	instructions: 'Is this page handwritten?',
	kind: { type: 'yes_no' }
};
const choice: Question = {
	key: 'kind',
	instructions: 'What kind of document is this page?',
	kind: {
		type: 'choice',
		options: [
			{ id: 'letter', description: '' },
			{ id: 'report', description: '' }
		]
	}
};
const scale: Question = {
	key: 'legible',
	instructions: 'How legible is this page?',
	kind: { type: 'scale', levels: ['Illegible', 'Hard to read', 'Easy to read'] }
};

function file(value: number | null, group: Group): SortedFile {
	return {
		source_id: `s-${value}`,
		file_name: 'letter-04.jpg',
		path: 'letter-04.jpg',
		kind: 'image',
		group,
		by: [{ value, group }],
		piece: 0,
		complete: true
	};
}

describe('the thresholds', () => {
	it('move over a probability, or over a scale’s levels', () => {
		expect(thresholdRange(yesNo)).toEqual({ min: 0, max: 1, step: 0.01 });
		expect(thresholdRange(scale)).toEqual({ min: 1, max: 3, step: 0.1 });
		expect(startingThresholds(yesNo)).toEqual({ lower: 0.3, upper: 0.7 });
		expect(startingThresholds(scale)).toEqual({ lower: 1.6, upper: 2.4 });
	});

	it('stay in range, on the step, and never cross', () => {
		const range = thresholdRange(yesNo);
		expect(moved(1.4, range)).toBe(1);
		expect(moved(-0.2, range)).toBe(0);
		expect(moved(0.333, range)).toBe(0.33);
		expect(moved(0.9, range, { atMost: 0.7 })).toBe(0.7);
		expect(moved(0.1, range, { atLeast: 0.3 })).toBe(0.3);
		expect(moved(Number.NaN, range)).toBe(0);
		expect(roundTo(0.1 + 0.2, 0.01)).toBe(0.3);
	});

	it('are written as the table writes a probability or a mean level', () => {
		expect(thresholdText(0.8, yesNo, 'en')).toBe('0.80');
		expect(thresholdText(2.45, scale, 'fr')).toBe('2,5');
	});
});

describe('the questions sorted by', () => {
	const questions = [yesNo, choice, scale];
	const by = (question: Question, others: SortQuestion[], id: number): SortQuestion => {
		const started = startQuestion(question, others, id);
		if (!started) throw new Error(`nothing of ${question.key} left`);
		return started;
	};

	it('are measured by an option, by a yes or a no, or by a scale’s level', () => {
		expect(answersOf(choice)).toEqual(['letter', 'report']);
		expect(answersOf(yesNo)).toEqual(['yes', 'no']);
		expect(answersOf(scale)).toEqual([]);
		expect(by(yesNo, [], 1)).toEqual({
			id: 1,
			key: 'handwritten',
			answer: 'yes',
			lower: 0.3,
			upper: 0.7
		});
		expect(by(scale, [], 1).answer).toBeNull();
	});

	it('are never the same answer twice', () => {
		const letter = by(choice, [], 1);
		expect(letter.answer).toBe('letter');
		expect(freeAnswer(choice, [letter])).toBe('report');
		const both = [letter, by(choice, [letter], 2)];
		expect(freeAnswer(choice, both)).toBeUndefined();
		expect(startQuestion(choice, both, 3)).toBeUndefined();
		// The no of a yes or no already asked would only undo it.
		expect(freeAnswer(yesNo, [by(yesNo, [], 1)])).toBeUndefined();
		expect(freeAnswer(scale, [by(scale, [], 1)])).toBeUndefined();
	});

	it('are added in the set’s order, a choice’s other options last', () => {
		const held: SortQuestion[] = [];
		const added: string[] = [];
		for (let next = nextQuestion(questions, held); next; next = nextQuestion(questions, held)) {
			held.push(by(next, held, held.length));
			added.push(`${next.key}=${held.at(-1)?.answer ?? ''}`);
		}
		expect(added).toEqual(['handwritten=yes', 'kind=letter', 'legible=', 'kind=report']);
	});

	it('are asked of Rust with their answers and thresholds', () => {
		const no = { ...by(yesNo, [], 1), answer: 'no', lower: 0.2, upper: 0.9 };
		expect(sortAsked([no, by(scale, [no], 2)], 'any')).toEqual({
			criteria: [
				{ question: 'handwritten', option: 'no', keep_at: 0.9, set_aside_below: 0.2 },
				{ question: 'legible', keep_at: 2.4, set_aside_below: 1.6 }
			],
			together: 'any'
		});
	});

	it('start again from their thresholds for another model’s answers', () => {
		const held = [
			{ ...by(choice, [], 1), answer: 'report', lower: 0.1, upper: 0.2 },
			by(scale, [], 2)
		];
		expect(startedAgain([yesNo, choice], held)).toEqual([
			{ id: 1, key: 'kind', answer: 'report', lower: 0.3, upper: 0.7 }
		]);
		expect(startedAgain([yesNo], held).map((h) => h.key)).toEqual(['handwritten']);
		// An option its set does not have leaves its place to a free one, never to one held twice.
		const gone = [
			{ ...by(choice, [], 1), answer: 'telegram' },
			{ ...by(choice, [], 2), answer: 'letter' }
		];
		expect(startedAgain([choice], gone).map((h) => h.answer)).toEqual(['letter', 'report']);
		expect(startedAgain([], held)).toEqual([]);
	});
});

describe('a file’s card', () => {
	it('says what its number measures', () => {
		expect(valueText(0.93, { question: yesNo }, m)).toBe('Yes: 0.93');
		expect(valueText(0.93, { question: yesNo, option: 'no' }, m)).toBe('No: 0.93');
		expect(valueText(0.4, { question: choice, option: 'letter' }, m)).toBe('letter: 0.40');
		expect(valueText(2.4, { question: scale }, m)).toBe('Mean level 2.4');
		expect(valueText(null, { question: yesNo }, m)).toBe('No answer');
	});

	it('is shown by the filter of its group', () => {
		const files = [
			file(0.9, 'kept'),
			file(0.5, 'check'),
			file(0.1, 'set_aside'),
			file(null, 'check')
		];
		expect(shownPlaces(files, 'all')).toEqual([0, 1, 2, 3]);
		expect(shownPlaces(files, 'check')).toEqual([1, 3]);
		expect(shownPlaces(files, 'set_aside')).toEqual([2]);
	});

	it('shows a text file by its first line with words on it', () => {
		expect(firstLine('\n\n  Register of letters, 1932  \nsecond')).toBe(
			'Register of letters, 1932'
		);
		expect(firstLine('a'.repeat(200), 10)).toBe(`${'a'.repeat(9)}…`);
		expect(firstLine('')).toBe('');
	});

	it('groups thousands as the interface’s language does', () => {
		expect(count(3104, 'en')).toBe('3,104');
		expect(count(3104, 'fr').replace(/\s/g, ' ')).toBe('3 104');
	});
});
