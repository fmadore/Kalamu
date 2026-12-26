// A document that took in another of the same job holds two files one set-up read (#636): the
// searches, the document's page and its choice of a reading keep the two apart by their file's
// name, and each opens its own. Against the sample data (`?mock&merged`: the bulletin's second
// sheet merged into it).

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

const FIRST = 'bulletin-1957-05.pdf';
const SECOND = 'bulletin-1957-05-suite.pdf';
/** What each file's own text says, and the other's does not. */
const FIRST_SAYS = 'Réception au Gouvernement général';
const SECOND_SAYS = 'Suite de la première feuille';

/** The faults the page itself met: a list whose two entries share a key is one. */
function faults(page: Page): string[] {
	const met: string[] = [];
	page.on('pageerror', (e) => met.push(e.message));
	return met;
}

test('each file’s matches of the search by words open that file, and Back returns to the match', async ({
	page
}) => {
	const met = faults(page);
	const main = await openView(page, 'search', '&merged');
	await main.getByRole('button', { name: 'Words', exact: true }).click();
	await main.getByRole('searchbox').first().fill('mosquée de Bamako');
	const results = main.locator('.result');
	await expect(results).toHaveCount(2);
	await expect(results.nth(0).locator('.result-name')).toContainText(FIRST);
	await expect(results.nth(1).locator('.result-name')).toContainText(SECOND);

	const text = main.getByRole('region', { name: 'Reading text' });
	for (const [i, says] of [FIRST_SAYS, SECOND_SAYS].entries()) {
		// The same page, the same match of the words: only the file differs.
		const match = results.nth(i).getByRole('button', { name: 'Open Page 1' });
		await match.click();
		await expect(text).toContainText(says);
		await main.getByRole('button', { name: 'Back', exact: true }).click();
		await expect(match).toBeFocused();
	}
	expect(met).toEqual([]);
});

test('the search by meaning names the file of each passage and opens it', async ({ page }) => {
	const met = faults(page);
	const main = await openView(page, 'search', '&merged&meaning=ready');
	await main.getByRole('button', { name: 'Meaning', exact: true }).click();
	await main
		.getByRole('searchbox', { name: 'Question or description' })
		.fill('la mosquée de Bamako et le minaret');
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	const passages = main.locator('.document').first().locator('.hit');
	const second = passages.filter({ hasText: SECOND });
	await expect(second).toHaveCount(1);
	await expect(passages.filter({ hasText: `${FIRST}` }).first()).toBeVisible();
	await second.click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText(SECOND_SAYS);
	expect(met).toEqual([]);
});

test('the document’s page lists both files’ results and offers both to read', async ({ page }) => {
	const met = faults(page);
	const main = await openView(page, 'document', '&merged');
	const results = main.getByRole('region', { name: 'Results', exact: true });
	const second = results.getByRole('row').filter({ hasText: SECOND });
	await expect(second).toHaveCount(2);
	await expect(results.getByRole('row').filter({ hasText: FIRST })).toHaveCount(2);

	const bar = main.getByRole('region', { name: 'Review', exact: true });
	await bar.getByRole('button', { name: 'Choose a reading' }).click();
	await page.getByRole('menuitem', { name: new RegExp(SECOND) }).click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText(SECOND_SAYS);
	expect(met).toEqual([]);
});

test('a document of one file names no file', async ({ page }) => {
	const main = await openView(page, 'search');
	await main.getByRole('button', { name: 'Words', exact: true }).click();
	await main.getByRole('searchbox').first().fill('mosquée de Bamako');
	await expect(main.locator('.result-name').first()).toBeVisible();
	await expect(main).not.toContainText(FIRST);
});
