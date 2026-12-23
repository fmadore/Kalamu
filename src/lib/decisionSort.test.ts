import { describe, expect, it } from 'vitest';
import type { Question } from './bindings/Question.js';
import type { SortedFile } from './bindings/SortedFile.js';
import {
	count,
	firstLine,
	moved,
	roundTo,
	shownPlaces,
	startingThresholds,
	thresholdRange,
	thresholdText,
	valueText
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

function file(value: number | null, group: SortedFile['placed']['group']): SortedFile {
	return {
		source_id: `s-${value}`,
		file_name: 'letter-04.jpg',
		path: 'letter-04.jpg',
		kind: 'image',
		placed: { value, group },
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

describe('a file’s card', () => {
	it('says what its number measures', () => {
		expect(valueText(file(0.93, 'kept'), yesNo, null, m)).toBe('Yes: 0.93');
		expect(valueText(file(0.4, 'check'), choice, 'letter', m)).toBe('letter: 0.40');
		expect(valueText(file(2.4, 'check'), scale, null, m)).toBe('Mean level 2.4');
		expect(valueText(file(null, 'check'), yesNo, null, m)).toBe('No answer');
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
