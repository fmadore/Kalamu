// A paragraph with the slips a draft gathers, written for this website, and what Kalamu's
// quotation check (crates/search) answered for each of its quotations against the article of
// 5 April 1911 in `newspaper.ts`. Run it again if the check changes: the verdicts, the words that
// differ and the page are its own.

export type Verdict = 'exact' | 'close' | 'differs' | 'not_found';

/** A quotation cut where words differ: an array holds what one side has and the other has not. */
export type Text = (string | [string])[];

export interface Quotation {
	verdict: Verdict;
	/** How many words differ. */
	words: number;
	draft: Text;
	source?: Text;
	/** The page the draft gives, and the page the words stand on. */
	cited: number;
	found?: number;
}

export const QUOTATIONS: Quotation[] = [
	{
		verdict: 'exact',
		words: 0,
		draft: ['enjoyed his freedom from pestilence but three days'],
		source: ['enjoyed his freedom from pestilence but three days'],
		cited: 3,
		found: 1
	},
	{
		verdict: 'close',
		words: 1,
		draft: ['stricken with that most potent of beauty-destroying ', ['diseases'], ', the mumps'],
		source: ['stricken with that most potent of beauty-destroying ', ['ailments'], ', the mumps'],
		cited: 1,
		found: 1
	},
	{
		verdict: 'differs',
		words: 5,
		draft: [
			'troubles never come ',
			['alone'],
			'; it might be said of them, as of primitive man, that they are gregarious'
		],
		source: [
			'troubles never come ',
			['singly. In fact'],
			' it might be said of them, as ',
			['is declared'],
			' of primitive man, that they are gregarious'
		],
		cited: 1,
		found: 1
	},
	{
		verdict: 'not_found',
		words: 0,
		draft: ['had given up all hope of a cure'],
		cited: 1
	}
];
