// What the ten scenes show: the names the demo data folder gives its project, jobs and files
// (docs/store-listing.md, *Screenshots*). A job renamed there is renamed here.

import type { Language } from './messages';

/** A set-up of scene 8: the provider's id, and the model as its menu names it. */
export interface SetUp {
	provider: string;
	model: string;
}

export interface Material {
	project: string;
	/** Scene 1: the job two models read, a reading of one of them in the difference to open, and
	 *  where the scan is looked at: its zoom in percent, and how far across and down (0 to 1). */
	comparison: { job: string; reading: string; scan?: { zoom: number; x: number; y: number } };
	/** Scene 2: the document ticked. */
	ticked: string;
	/** Scene 3. */
	handwriting: { job: string };
	/** Scene 4: the run stopped after its first step. */
	run: string;
	/** Scene 5. */
	question: Record<Language, string>;
	/** Scene 6: the words of the line played. */
	transcript: { job: string; line: string };
	/** Scene 7: the answer the table is filtered to, as each language shows it. */
	screening: { answer: Record<Language, string> };
	/** Scene 8: the folder added (the native dialog's answer), the prompt's id, two set-ups. */
	newJob: { folder: string; preset: string; setups: [SetUp, SetUp] };
	/** Scene 9. */
	contents: { job: string };
}

/** The demo data folder's; `issues` is the folder of the nine issues of *The Daily Nebraskan*. */
export function nebraskan(issues: string): Material {
	return {
		project: 'The Daily Nebraskan, Lincoln 1911',
		comparison: {
			job: 'Daily Nebraskan, 5 April 1911',
			reading: 'Hathawey',
			scan: { zoom: 195, x: 0.95, y: 0.35 }
		},
		ticked: 'The Daily Nebraskan 1911-04-05',
		handwriting: { job: 'Dodington report, 1755' },
		run: 'Daily Nebraskan, spring 1911',
		question: {
			en: 'students kept away from classes by illness',
			fr: 'étudiants empêchés d’aller en cours par la maladie',
			de: 'Studierende, die wegen Krankheit vom Unterricht fernblieben'
		},
		transcript: { job: 'Interview, Ouagadougou', line: 'On composait encore les titres' },
		screening: { answer: { en: 'Relevant', fr: 'Pertinent', de: 'Relevant' } },
		newJob: {
			folder: issues,
			preset: 'text_extraction.newspaper',
			setups: [
				{ provider: 'gemini', model: 'Gemini Helium' },
				{ provider: 'mistral', model: 'Mistral OCR 4.1' }
			]
		},
		contents: { job: 'Daily Nebraskan, 24 May 1911' }
	};
}
