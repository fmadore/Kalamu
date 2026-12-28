// The works publications cite (#664) against the sample data (`?mock`), in both engines. New
// job finds the pages of each file's bibliography, or takes those typed, and sends no other.

import { expect, test, type Page } from '@playwright/test';
import { openMock, openView, primary } from './helpers.js';

type Asked = { __kalamuJobAsked?: { sources: { file_name: string; chosen_pages?: unknown }[] } };

/** New job on *Extract bibliographic references*, three publications added. */
async function publications(page: Page) {
	const main = await openMock(page, 'publications&view=new');
	await main.getByRole('button', { name: /^Extract bibliographic references/ }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
	await expect(main.getByText('keita-2010.pdf').first()).toBeVisible();
	return main;
}

test('New job reads only the pages the bibliographies are on, once they are found', async ({
	page
}) => {
	const main = await publications(page);
	await expect(main).toContainText('3 files · 351 pages');
	const offer = main.getByRole('region', { name: 'Read only the bibliographies' });
	await expect(offer).toContainText('on this computer');
	await offer.getByRole('button', { name: 'Find their pages' }).click();
	// The file with no text to look in says so, under its own row; the others have their pages.
	await expect(offer).toContainText('Found in 2 of 3 files.');
	const files = main.locator('[data-source]');
	await expect(files.filter({ hasText: 'diallo-kone-2021.pdf' })).toContainText(
		'pages 22–25 of 25'
	);
	await expect(files.filter({ hasText: 'fall-2012.pdf' })).toContainText('pages 289–308 of 312');
	await expect(files.filter({ hasText: 'keita-2010.pdf' })).toContainText(
		'This file has no text to look in: every page will be read.'
	);
	await expect(main).toContainText('3 files · 38 of 351 pages');
	// The formats a bibliography starts with, and no other task's.
	await expect(main.getByRole('checkbox', { name: 'BibTeX (.bib)' })).toBeChecked();
	await expect(main.getByRole('checkbox', { name: 'Word (.docx)' })).not.toBeChecked();

	await page.keyboard.press(`${await primary(page)}+Enter`);
	await expect
		.poll(() => page.evaluate(() => (window as Asked).__kalamuJobAsked?.sources))
		.toMatchObject([
			{ file_name: 'diallo-kone-2021.pdf', chosen_pages: [{ first: 22, last: 25 }] },
			{ file_name: 'fall-2012.pdf', chosen_pages: [{ first: 289, last: 308 }] },
			{ file_name: 'keita-2010.pdf' }
		]);
});

test('the pages of a file are typed, refused when it has none such, and left again', async ({
	page
}) => {
	const main = await publications(page);
	const row = main.locator('[data-source]').filter({ hasText: 'fall-2012.pdf' });
	await row.getByRole('button', { name: 'Choose pages…' }).focus();
	await page.keyboard.press('Enter');
	const pages = row.getByRole('textbox', { name: 'Pages to read' });
	await expect(pages).toBeFocused();
	await pages.fill('300-320');
	await page.keyboard.press('Enter');
	await expect(row.getByRole('alert')).toHaveText(
		'fall-2012.pdf has no page 320. Correct the pages chosen for it.'
	);
	await expect(pages).toHaveAttribute('aria-invalid', 'true');
	await pages.fill('p. 289-308; 311');
	await page.keyboard.press('Enter');
	await expect(row).toContainText('pages 289–308, 311 of 312');
	// The form closes, and the focus goes back to what opened it.
	await expect(pages).toHaveCount(0);
	await expect(row.getByRole('button', { name: 'Choose pages…' })).toBeFocused();
	await expect(main).toContainText('3 files · 60 of 351 pages');

	// Escape closes it without a change; the other tasks read by page keep the choice, and one
	// that reads a file whole leaves it aside until it is wanted again.
	await page.keyboard.press('Enter');
	await expect(pages).toHaveValue('289-308, 311');
	await pages.fill('1');
	await page.keyboard.press('Escape');
	await expect(row).toContainText('pages 289–308, 311 of 312');
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	await expect(row).toContainText('312 pages');
	await expect(row.getByRole('button', { name: 'Choose pages…' })).toHaveCount(0);
	await main.getByRole('button', { name: /^Extract text/ }).click();
	await expect(row).toContainText('pages 289–308, 311 of 312');
	await expect(main.getByRole('region', { name: 'Read only the bibliographies' })).toHaveCount(0);

	await row.getByRole('button', { name: 'Choose pages…' }).click();
	await row.getByRole('button', { name: 'Read every page' }).click();
	await expect(row).toContainText('312 pages');
});

test('a job of references is listed and filtered as one', async ({ page }) => {
	const main = await openView(page, 'all-jobs', '&bibliography');
	await main.getByRole('combobox', { name: 'Task' }).selectOption('references');
	const rows = main.getByRole('row').filter({ hasText: 'Works cited, two publications' });
	await expect(rows).toHaveCount(1);
	await expect(rows).toContainText('Extract bibliographic references');
});
