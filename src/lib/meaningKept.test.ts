import { describe, expect, it } from 'vitest';
import type { ProjectAnswer } from './bindings/ProjectAnswer.js';
import { keepAnswer, keptAnswer } from './meaningKept.js';

const answer: ProjectAnswer = {
	query: 'the mosque',
	provider: 'gemini',
	model: 'gemini-helium',
	passages: [],
	outcome: 'answered',
	answered: true,
	sentences: [],
	unchecked: [],
	left_out: 0,
	written_by: { provider: 'gemini', model: 'gemini-helium', written_at: 0 },
	cost_usd: null,
	cached: false
};

describe('the answer kept while its passages are reviewed', () => {
	it('is found again for the search it was written from, and for no other', () => {
		keepAnswer('project', 'first', answer);
		expect(keptAnswer('project', 'first')).toEqual(answer);
		// The same question, asked in another collection (#633).
		expect(keptAnswer('project', 'second')).toBeNull();
		expect(keptAnswer('another project', 'first')).toBeNull();
		keepAnswer('project', 'second', null);
		expect(keptAnswer('project', 'first')).toBeNull();
	});
});
