// A translation looked at beside its original (#679), against the sample data (`?mock`), in both
// engines (`src/lib/dev/mockTranslated.ts`): over each page of the review, the passages to read
// again and why; one chosen, shown in both texts; one found right, no longer listed and taken
// back; what goes with a correction; and the job's page, with the way to the first and the report.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView, pressTo } from './helpers.js';

/** The passages listed over the two texts. */
const listOf = (main: Locator) => main.getByRole('region', { name: /to read again/ });

/** The words the browser marks in the translation. */
const marked = (page: Page) =>
	page.evaluate(() => [...(CSS.highlights.get('doubt') ?? [])].map((r) => (r as Range).toString()));

async function onPage(main: Locator, name: string) {
	const shown = main.getByRole('combobox', { name: 'Review' }).locator('option:checked');
	await expect(shown).toHaveText(name);
}

test('a passage to read again is shown in both texts', async ({ page }) => {
	const main = await openView(page, 'review-translation');
	const list = listOf(main);
	await expect(list.getByRole('heading')).toHaveText('2 passages to read again');
	await expect(list.getByRole('listitem')).toHaveCount(2);
	await expect(list).toContainText('What is not listed may still be wrong.');

	// The scan gives way to the text the model read, the number marked there.
	await list.getByRole('button', { name: /“1957” is not in the translation.*“1975”/ }).click();
	const source = main.getByRole('region', { name: 'Source' });
	await expect(source.locator('mark')).toHaveText('1957');
	await expect.poll(() => marked(page)).toHaveLength(1);
	expect((await marked(page))[0]).toMatch(/^The district commander visited .* francs a kilo\.$/);

	// Another chosen takes its place; a term is marked as the page writes it.
	await list.getByRole('button', { name: /The glossary has “medersa” for “médersa”/ }).click();
	await expect(source.locator('mark')).toHaveText('médersa');
	await expect.poll(async () => (await marked(page))[0]).toMatch(/^The marabouts of Sebba/);
	await expect(list.getByRole('button', { pressed: true })).toHaveCount(1);
});

test('paragraphs that nothing translates are shown, and where they would be', async ({ page }) => {
	const main = await openView(page, 'review-translation');
	await listOf(main).getByRole('button', { name: 'Next: Page 2' }).click();
	await onPage(main, 'Page 2');
	// The focus is on the first of them: it is shown with the keyboard alone.
	const missing = listOf(main).getByRole('button', {
		name: /^A paragraph that nothing seems to translate/
	});
	await expect(missing).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(main.getByRole('region', { name: 'Source' }).locator('mark')).toHaveText(
		/^L’imam a exposé longuement .* au prochain départ\.$/
	);
	expect(await marked(page)).toEqual([]);
	const before = main.locator('.line', { hasText: 'in front of the great mosque.' });
	await expect(before).toHaveAttribute('data-gap', 'after');
	// Turned to another page, the mark is gone with it.
	await listOf(main).getByRole('button', { name: 'Next: Page 4' }).click();
	await onPage(main, 'Page 4');
	await expect(main.locator('[data-gap]')).toHaveCount(0);
});

test('one found right is no longer listed, and can be looked at again', async ({ page }) => {
	const main = await openView(page, 'review-translation');
	const right = listOf(main).getByRole('button', { name: 'It is right' });
	await pressTo(page, right.first(), 'Tab', 60);
	await page.keyboard.press('Enter');
	const list = listOf(main);
	await expect(list.getByRole('heading')).toHaveText('1 passage to read again');
	// The keyboard goes on with the one that took its place.
	await expect(right).toBeFocused();
	await page.keyboard.press('Enter');

	const none = main.getByRole('region', { name: 'Nothing left to read again on this page' });
	await expect(none).toBeVisible();
	await none.getByRole('button', { name: '2 found right' }).click();
	await expect(none.getByRole('listitem')).toHaveCount(2);
	await none.getByRole('button', { name: 'Look at it again' }).first().click();
	await expect(listOf(main).getByRole('heading')).toHaveText('1 passage to read again');
	// The translation itself is as the model wrote it.
	await expect(main.getByText('between 12 January and 18 March 1975')).toBeVisible();
});

test('a correction, or the page marked reviewed, leaves nothing to read again', async ({
	page
}) => {
	const main = await openView(page, 'review-translation');
	await main.getByRole('button', { name: 'Correct', exact: true }).click();
	const editor = main.getByRole('textbox', { name: /^Correct/ });
	// What there is to correct stays in view while it is.
	await listOf(main)
		.getByRole('button', { name: /“1957” is not in the translation/ })
		.click();
	await expect(main.getByRole('region', { name: 'Source' }).locator('mark')).toHaveText('1957');
	await editor.fill((await editor.inputValue()).replace('1975', '1957'));
	await main.getByRole('button', { name: /^Save correction/ }).click();
	// Saved as corrected, and so as reviewed: the way to the next page is still there.
	const none = main.getByRole('region', { name: 'Nothing left to read again on this page' });
	await expect(none.getByRole('button', { name: 'Next: Page 2' })).toBeVisible();
	await main.getByRole('button', { name: /^Reviewed/ }).click();
	await expect(listOf(main).getByRole('listitem')).toHaveCount(1);
	await expect(listOf(main)).toContainText('The glossary has “medersa”');
});

test('the job says what is left, opens the first, and saves the report', async ({ page }) => {
	const main = await openView(page, 'jobs-translation');
	const part = main.getByRole('region', { name: 'Against the original' });
	await expect(part).toContainText('4 passages to read again, on 3 pages or parts');
	await expect(part).toContainText('1 found right');
	await part.getByRole('button', { name: 'Save the report…' }).click();
	await expect(part.getByRole('status')).toContainText('The report was saved as JSON');
	const at = await page.evaluate(
		() => (window as { __kalamuTranslationReport?: string }).__kalamuTranslationReport
	);
	expect(at).toMatch(/Dori reports, in English translation report\.json$/);
	await part.getByRole('button', { name: 'Read them' }).click();
	await onPage(main, 'Page 1');
	await expect(listOf(main).getByRole('listitem')).toHaveCount(2);
});
