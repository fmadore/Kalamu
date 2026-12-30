// New job with a folder of a thousand files (#584), against the sample data's (`?rows=`,
// src/lib/dev/mockLarge.ts), of which page-00437 and page-00937 cannot be opened: the first
// files are drawn, then more on asking, and one that cannot be read is seen wherever it stands.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

async function addFolder(page: Page): Promise<{ main: Locator; files: Locator }> {
	const main = await openView(page, 'new', '&rows=1000');
	await main.getByRole('button', { name: 'Add files' }).click();
	const files = main.locator('ul.file-rows > li');
	await expect(files.first()).toBeVisible();
	return { main, files };
}

test('a file that cannot be read is seen however far down the list it stands', async ({ page }) => {
	const { main, files } = await addFolder(page);
	const total = await main.getByText(/^\d+ of \d+ shown$/).textContent();
	expect(total).toBe('202 of 1002 shown');
	await expect(files).toHaveCount(202);
	const far = files.filter({ hasText: 'page-00437.pdf' });
	await expect(far).toContainText('The PDF could not be opened.');
	await expect(files.last()).toContainText('page-00937.pdf');

	// Removing it takes that file out, not the one drawn in its place in the list.
	await far.getByRole('button', { name: 'Remove page-00437.pdf' }).click();
	await expect(far).toHaveCount(0);
	await expect(main.getByText('201 of 1001 shown')).toBeVisible();
	await expect(files.filter({ hasText: 'page-00937.pdf' })).toHaveCount(1);
});

test('more files are drawn on asking, each once, the keyboard going on from the first of them', async ({
	page
}) => {
	const { main, files } = await addFolder(page);
	await main.getByRole('button', { name: 'Show 200 more' }).click();
	await expect(files).toHaveCount(402);
	// The two sample files come first, so the 201st is page-00199.
	await expect(main.getByRole('button', { name: 'Remove page-00199.pdf' })).toBeFocused();
	// The two files that cannot be opened are drawn beside them until their own place is reached.
	for (const drawn of [601, 801, 1000]) {
		await main.getByRole('button', { name: 'Show 200 more' }).click();
		await expect(files).toHaveCount(drawn);
	}
	await main.getByRole('button', { name: 'Show 2 more' }).click();
	await expect(files).toHaveCount(1002);
	await expect(main.getByText(/^\d+ of \d+ shown$/)).toHaveCount(0);
	const names = await files.locator('.file-name').allTextContents();
	expect(new Set(names).size).toBe(1002);
	expect(names.at(-1)).toBe('page-01000.pdf');
});

test('the job’s name and its files are kept while another screen is read', async ({ page }) => {
	const { main, files } = await addFolder(page);
	await main.getByRole('textbox', { name: 'Name of the job' }).fill('Fonds du gouverneur');
	const bar = page.getByRole('navigation').first();
	await bar.getByRole('button', { name: 'Jobs' }).click();
	await expect(files).toHaveCount(0);
	await bar.getByRole('button', { name: 'New job' }).click();
	await expect(main.getByRole('textbox', { name: 'Name of the job' })).toHaveValue(
		'Fonds du gouverneur'
	);
	await expect(main.getByText('202 of 1002 shown')).toBeVisible();
});
