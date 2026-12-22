// The stores' screenshots (`npm run screenshots:store`, e2e-store/), each scene reached on the
// sample data in both languages: what a change to the interface breaks in them shows here, since
// the screenshots themselves are taken by hand, on a data folder CI does not have.

import { expect, test } from '@playwright/test';
import { refusals, visibleWords } from '../e2e-store/checks.js';
import type { Material } from '../e2e-store/material.js';
import { LANGUAGES, WORDS } from '../e2e-store/messages.js';
import { SCENES, settle } from '../e2e-store/scenes.js';
import { openMock } from './helpers.js';

/** The sample data's names for what the demo data folder holds. */
const sample: Material = {
	project: 'Missions in French West Africa',
	comparison: {
		job: 'Bulletin, May 1957',
		reading: 'minaret',
		scan: { zoom: 150, x: 1, y: 0.3 }
	},
	ticked: 'Bulletin, May 1957',
	handwriting: { job: 'Rapports de cercle, Dori' },
	run: 'Bulletin, June 1957',
	question: { en: 'the mosque of Bamako', fr: 'la mosquée de Bamako' },
	transcript: { job: 'Entretiens Ouagadougou', line: 'imam de la mosquée' },
	screening: { answer: { en: 'Relevant', fr: 'Pertinent' } },
	newJob: {
		folder: '',
		preset: 'text_extraction.newspaper',
		setups: [
			{ provider: 'gemini', model: 'Gemini' },
			{ provider: 'mistral', model: 'Mistral OCR' }
		]
	},
	contents: { job: 'An-Nasr, issue 12' }
};

test.use({ viewport: { width: 1536, height: 832 } });

for (const language of LANGUAGES) {
	for (const scene of SCENES) {
		test(`${scene.name} is reached in ${language}`, async ({ page }) => {
			await openMock(page, `idle&meaning=ready&lang=${language}`);
			await scene.set({
				page,
				m: WORDS[language],
				language,
				material: sample,
				answer: () => undefined
			});
			await settle(page);
			const words = await visibleWords(page);
			expect(words).toContain(WORDS[language].nav.projects);
			// The sample data shows what the checks look for: a missing file, and on the Mac App Store
			// the link its build leaves out.
			expect(refusals(words, WORDS[language], '', false)).toEqual(
				words.includes(WORDS[language].projects.missing) ? [expect.stringContaining('“')] : []
			);
			expect(refusals(words, WORDS[language], '', true).at(-1)).toContain(
				WORDS[language].support.link
			);
		});
	}
}

test('the words of a page keep it out of a listing', () => {
	const refused = (words: string, user = '') => refusals(words, WORDS.en, user, false);
	expect(refused('C:\\Users\\someone\\Documents')).toHaveLength(1);
	expect(refused('/Users/someone/Documents')).toHaveLength(1);
	expect(refused('Correspondence of Ada Example', 'ada')).toHaveLength(1);
	expect(refused('Canada, 1911', 'ada')).toEqual([]);
	expect(refused(WORDS.en.settings.getKey)).toHaveLength(1);
	expect(refused('The Daily Nebraskan, Lincoln 1911')).toEqual([]);
});
