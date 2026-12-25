// Words in letters of another alphabet (#607), against the sample data (`?mock&letters`), in both
// engines: the review names them above the text, each with its alphabet and beside the models that
// wrote it, and no longer once they are corrected or the page is marked reviewed.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

const BOTH = 'Letters from another alphabet: Arabic in “۲” and Cyrillic in “Bамаkо”.';
const FIGURE = 'Letters from another alphabet: Arabic in “۲”.';

/** The review at the page that holds them. */
async function openPage(page: Page): Promise<Locator> {
	const main = await openView(page, 'review', '&letters');
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	const shown = main.getByRole('combobox', { name: 'Review' }).locator('option:checked');
	await expect(shown).toHaveText('Page 2');
	return main;
}

/** What is said above the text, a line for each note, without the marks that keep a word apart. */
const said = (main: Locator) =>
	main.getByRole('note').evaluateAll((notes) =>
		notes.map((note) =>
			(note.textContent ?? '')
				.replace(/[\u2068\u2069]/g, '')
				.replace(/\s+/g, ' ')
				.trim()
		)
	);

test('each model’s words are named with their alphabet, until they are corrected', async ({
	page
}) => {
	const main = await openPage(page);
	const check = 'Check these words against the source.';
	await expect.poll(() => said(main)).toEqual([`a ${BOTH} ${check}`, `b ${FIGURE} ${check}`]);

	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const editor = main.getByRole('textbox', { name: /^Correct/ }).first();
	await editor.fill('La réunion tenue le 2 mai à la mosquée de Bamako.');
	await main.getByRole('button', { name: /^Save correction/ }).click();
	await expect.poll(() => said(main)).toEqual([`b ${FIGURE} ${check}`]);
});

test('a page marked as reviewed has nothing left to check', async ({ page }) => {
	const main = await openPage(page);
	await expect.poll(async () => (await said(main)).length).toBe(2);
	await main.getByRole('button', { name: /^Mark as reviewed/ }).click();
	await expect.poll(async () => (await said(main)).length).toBeLessThan(2);
});
