// A project's missing original files found again (issue #213): the project's page says how many
// documents miss their file and offers Find the files…; a folder chosen is looked through for
// files of the same content, what is found is shown before anything changes, a file of the same
// name but other content is never used, and the search can be stopped. A project file opened
// with its photographs' preparations says so (#53).

import { expect, test, type Page } from '@playwright/test';

async function open(page: Page, query = ''): Promise<void> {
	await page.goto(`/?mock&view=project${query}`);
	await page.waitForLoadState('networkidle');
}

const missingRow = (page: Page) =>
	page.getByRole('main').getByRole('row').filter({ hasText: 'lettre-1912-pere-eric' });

test('a missing file is found by its content and used once confirmed', async ({ page }) => {
	await open(page);
	const main = page.getByRole('main');
	await expect(main).toContainText(
		'The file of 1 document is missing: its results are kept, but its pages cannot be shown or read again.'
	);
	await expect(missingRow(page)).toContainText('File missing');
	await main.getByRole('button', { name: 'Find the files…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Find the missing files' });
	await expect(dialog).toContainText('whatever their names. Nothing is moved, copied or changed.');
	await dialog.getByRole('button', { name: 'Choose a folder…' }).click();
	const report = dialog.getByRole('status');
	await expect(report).toContainText('2318 files looked at');
	await expect(report).toContainText('Found: 1 file');
	// Found under another name: by its content.
	await expect(report).toContainText('lettre-1912-pere-eric: ');
	await expect(report).toContainText('\\1912\\scan 0042.pdf');
	// Nothing changed until confirmed.
	expect(await page.evaluate(() => window.__kalamuRelinked)).toBeUndefined();
	await dialog.getByRole('button', { name: 'Use this file' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.locator('.toast')).toHaveText(
		'1 document uses the file found: its pages show again.'
	);
	const relinked = await page.evaluate(() => window.__kalamuRelinked);
	expect(relinked?.map((f) => f.path)).toEqual([
		'C:\\Archives\\Letters\\lettre-1912-pere-eric.pdf'
	]);
	await expect(missingRow(page)).not.toContainText('File missing');
	await expect(main.getByRole('button', { name: 'Find the files…' })).toHaveCount(0);
});

test('a file of the same name but other content is shown and never used', async ({ page }) => {
	await open(page, '&different-file');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Find the files…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Find the missing files' });
	await dialog.getByRole('button', { name: 'Choose a folder…' }).click();
	const report = dialog.getByRole('status');
	await expect(report).toContainText('None of the missing files is in this folder.');
	await expect(report).toContainText('Same name, other content: not used');
	await expect(report).toContainText('\\1912\\lettre-1912-pere-eric.pdf');
	await expect(report).toContainText('Still missing: 1 file');
	await expect(dialog.getByRole('button', { name: /^Use / })).toHaveCount(0);
	await expect(dialog.getByRole('button', { name: 'Choose another folder…' })).toBeVisible();
	await dialog.getByRole('button', { name: 'Close' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(missingRow(page)).toContainText('File missing');
});

test('a search is stopped and says what it found until then', async ({ page }) => {
	await open(page, '&slow-search');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Find the files…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Find the missing files' });
	await dialog.getByRole('button', { name: 'Choose a folder…' }).click();
	await expect(dialog.getByRole('status')).toContainText('Looking…');
	await dialog.getByRole('button', { name: 'Stop' }).click();
	const report = dialog.getByRole('status');
	await expect(report).toContainText('You stopped the search: here is what it found until then.');
	await expect(report).toContainText('1204 files looked at');
	await expect(report).toContainText('Still missing: 1 file');
});

test('a project file opened with its photographs’ preparations says so', async ({ page }) => {
	await page.goto('/?mock&view=projects&prepared');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Open a project file…' }).click();
	const said = main.getByRole('status').filter({ hasText: 'is open' });
	await expect(said).toContainText(
		'The way 6 photographed pages were turned or cropped came with it, for the next jobs on them.'
	);
	await expect(said).toContainText(
		'This computer had already prepared 1 of those pages its own way: that one was kept as it was.'
	);
	// Saved without its originals: where they are found again.
	await expect(said).toContainText('Find the files… on the project’s page');
});
