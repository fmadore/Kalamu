// A project's texts read as a whole, against the sample data (`?mock`): a word in context and
// its line opened in the review and come back from (#479); a quotation and a draft checked, with
// what differs (#478); the timeline by keyboard, and a concordance's documents on it (#482).
// What is found, graded and dated is Rust's, tested there.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

async function kind(page: Page, name: string) {
	const main = await openView(page, 'search');
	await main.getByRole('button', { name, exact: true }).click();
	return main;
}

test('a word is listed in context, and its line opens the review and is come back to', async ({
	page
}) => {
	const main = await kind(page, 'Words in context');
	await main.getByRole('searchbox', { name: 'Word to list' }).fill('mosqu*');
	await main.getByRole('button', { name: 'List', exact: true }).click();
	await expect(main).toContainText(/\d+ occurrences in \d documents?, among/);
	await expect(main).toContainText(/Read the text of \d of \d+ documents/);
	const lines = main.getByRole('region', { name: 'Lines' });
	await expect(lines.locator('mark').first()).toHaveText(/mosquée/);
	// Accents count, and are said to.
	await main.getByRole('searchbox', { name: 'Word to list' }).fill('mosquee');
	await main.getByRole('button', { name: 'List', exact: true }).click();
	await expect(main).toContainText('This word does not stand in the text read.');
	await main.getByText('Options', { exact: true }).click();
	await main.getByRole('checkbox', { name: 'Ignore accents' }).check();
	const first = lines.getByRole('listitem').first().getByRole('button');
	await expect(first).toBeVisible();

	// The year's bar is reached and read by keyboard.
	const chart = main.getByRole('region', { name: 'Over time' });
	const bar = chart.getByRole('button', { name: /^1957: \d+ occurrences?, .* per 10,000 words/ });
	await bar.focus();
	await expect(chart.locator('.said')).toContainText('1957');

	await first.click();
	await expect(page.locator('.text.numbered').first()).toBeVisible();
	await page.getByRole('button', { name: 'Back', exact: true }).first().click();
	await expect(lines.getByRole('listitem').first().getByRole('button')).toBeFocused();
});

test('a concordance’s documents go to the timeline', async ({ page }) => {
	const main = await kind(page, 'Words in context');
	await main.getByRole('searchbox', { name: 'Word to list' }).fill('mosquée');
	await main.getByRole('searchbox', { name: 'Word to list' }).press('Enter');
	await main.getByRole('button', { name: 'Show these documents on the timeline' }).click();
	await expect(main.getByRole('list', { name: 'Compare' })).toContainText('mosquée');
	await expect(main.getByRole('region', { name: 'mosquée' })).toBeVisible();
	await main.getByRole('button', { name: 'Remove mosquée' }).click();
	await expect(main.getByRole('region', { name: 'The whole project' })).toBeVisible();

	// The word search's too.
	await main.getByRole('button', { name: 'Search', exact: true }).click();
	await main.getByRole('button', { name: 'Words', exact: true }).click();
	await main.getByRole('searchbox').fill('Bamako');
	await main.getByRole('button', { name: 'Show these documents on the timeline' }).click();
	await expect(main.getByRole('region', { name: 'Bamako', exact: true })).toBeVisible();
});

test('a quotation is graded with the words that differ, and a draft’s are filtered', async ({
	page
}) => {
	const main = await kind(page, 'Quotations');
	await main
		.getByRole('textbox', { name: 'A quotation' })
		.fill('la réunion tenue à la mosquée de Bamako a réuni plus de deux cents fidèles');
	await main.getByRole('button', { name: 'Check it' }).click();
	const card = main.getByRole('listitem').filter({ hasText: 'Close' });
	await expect(card.locator('del')).toHaveText('réuni');
	await expect(card.locator('ins')).toHaveText('rassemblé');

	await main.getByRole('button', { name: 'Check a Word draft…' }).click();
	const show = main.getByRole('group', { name: 'Show' });
	await expect(show.getByRole('button', { name: 'Not found 1' })).toBeVisible();
	await show.getByRole('button', { name: 'Differs 1' }).click();
	await expect(main.locator('li.card')).toHaveCount(1);
	await expect(main.locator('li.card')).toContainText('Footnote 2');
	await expect(main.locator('li.card')).toContainText('Another page than the one cited');
	await show.getByRole('button', { name: /^All/ }).click();
	await main
		.locator('li.card')
		.nth(1)
		.getByRole('button', { name: /^Open in the review/ })
		.click();
	await expect(page.locator('.text.numbered').first()).toBeVisible();
});

test('the timeline lists a year’s documents, by keyboard, and what has no date', async ({
	page
}) => {
	const main = await openView(page, 'timeline');
	const whole = main.getByRole('region', { name: 'The whole project', exact: true });
	const bars = whole.getByRole('group', { name: 'The whole project' }).getByRole('button');
	await bars.first().focus();
	await expect(bars.first()).toHaveAccessibleName(/^1912: 1 document, 1 with an uncertain date$/);
	await page.keyboard.press('ArrowRight');
	await expect(bars.nth(1)).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(main.getByRole('region', { name: 'The whole project, 1956' })).toBeVisible();
	await expect(whole).toContainText('Dated over a longer range (1)');
	await main.getByRole('combobox', { name: 'Bars' }).selectOption({ label: 'By decade' });
	await expect(bars.last()).toHaveAccessibleName(/^1950 to 1959: 2 documents$/);

	// Compared as shares, each bar still stands on the base of its plot.
	await main.getByRole('combobox', { name: 'Add a collection' }).selectOption('Letters');
	await main.getByRole('combobox', { name: 'Add a collection' }).selectOption('Bulletins');
	await main.getByRole('combobox', { name: 'Show' }).selectOption({ label: 'Share of each group' });
	const letters = main.getByRole('group', { name: 'Letters' }).getByRole('button').first();
	await expect(letters).toHaveAccessibleName(/50% of the group’s dated documents$/);
	const base = await letters.evaluate(
		(bar) =>
			bar.getBoundingClientRect().bottom -
			(bar.querySelector('.fill')?.lastElementChild?.getBoundingClientRect().bottom ?? 0)
	);
	expect(Math.abs(base)).toBeLessThan(1);
});
