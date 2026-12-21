// Back from a passage's or a quotation's review finds Search as it was left (#388, H6 of the Mac
// test day): the question, the kind of search and its filters, the results, the answer written
// from them, and where the screen was scrolled to, with nothing asked of a model again. Against
// the sample data (`?mock&view=search&meaning=ready`, the text already prepared).

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });
// A window small enough for the answer to lie below the fold.
test.use({ viewport: { width: 1280, height: 720 } });

/** How far the work area is scrolled. */
const scrolled = (page: Page) => page.getByRole('main').evaluate((el) => el.scrollTop);

test('back from a quotation’s review finds the question, its results, the answer and the scroll', async ({
	page
}) => {
	page.on('dialog', (d) => void d.accept());
	await openView(page, 'search', '&meaning=ready');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Meaning', exact: true }).click();
	const question = main.getByRole('searchbox', { name: 'Question or description' });
	await question.fill('the mosque of Bamako and its imam');
	await main.getByRole('combobox', { name: 'Readings' }).selectOption({ index: 1 });
	const readings = await main.getByRole('combobox', { name: 'Readings' }).inputValue();
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	await expect(main).toContainText(/closest documents? of \d+ compared/);
	await main.getByRole('button', { name: 'Write an answer from these passages' }).click();
	await main.getByRole('button', { name: 'Write the answer' }).click();
	const panel = main.getByTestId('meaning-answer');
	await expect(panel).toContainText('Cost: $0.003');

	const quote = panel.getByRole('button', { name: 'Open these words of passage 1 in the review' });
	// A barely visible quotation can require only a few pixels of scrolling.
	// Start the round trip well down the page, regardless of the system font.
	await quote.evaluate((el) => el.scrollIntoView({ block: 'center' }));
	await expect(quote).toBeInViewport();
	const left = await scrolled(page);
	expect(left).toBeGreaterThan(100);
	await quote.click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toBeVisible();

	await main.getByRole('button', { name: 'Back', exact: true }).click();
	await expect(question).toHaveValue('the mosque of Bamako and its imam');
	await expect(main.getByRole('button', { name: 'Meaning', exact: true })).toHaveAttribute(
		'aria-pressed',
		'true'
	);
	await expect(main.getByRole('combobox', { name: 'Readings' })).toHaveValue(readings);
	await expect(main).toContainText(/closest documents? of \d+ compared/);
	// The answer shown as it was, its cost the one paid: not asked again ("Asked before").
	await expect(panel).toContainText('Cost: $0.003');
	await expect(panel).not.toContainText('Asked before');
	await expect.poll(() => scrolled(page)).toBeGreaterThan(left - 2);
	expect(await scrolled(page)).toBeLessThan(left + 2);
});

test('back from a match’s review finds the search by words where it was left', async ({ page }) => {
	await openView(page, 'search');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Words', exact: true }).click();
	const words = main.getByRole('searchbox').first();
	await words.fill('mosquée');
	const matches = main.getByRole('button', { name: /^Open / });
	await expect(matches.first()).toBeVisible();
	const last = matches.last();
	await last.scrollIntoViewIfNeeded();
	const left = await scrolled(page);
	await last.click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toBeVisible();

	await main.getByRole('button', { name: 'Back', exact: true }).click();
	await expect(words).toHaveValue('mosquée');
	await expect(matches.first()).toBeVisible();
	await expect(last).toBeFocused();
	await expect.poll(() => scrolled(page)).toBeGreaterThan(left - 2);
	expect(await scrolled(page)).toBeLessThan(left + 2);
});
