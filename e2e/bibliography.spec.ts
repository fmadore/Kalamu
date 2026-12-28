// The works publications cite (#664) against the sample data (`?mock`), in both engines. New
// job finds the pages of each file's bibliography, or takes those typed, and sends no other; the
// review shows each work beside its page, why it should be checked, and puts right what was read
// wrong (`src/lib/dev/mockBibliography.ts`); the job's page writes them all as one file.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openMock, openView, pressTo, primary } from './helpers.js';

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

test('the keyboard stays on the offer as its buttons give way to one another', async ({ page }) => {
	const main = await publications(page);
	const offer = main.getByRole('region', { name: 'Read only the bibliographies' });
	await offer.getByRole('button', { name: 'Find their pages' }).press('Enter');
	const every = offer.getByRole('button', { name: 'Read every page' });
	await expect(every).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(offer.getByRole('button', { name: 'Find their pages' })).toBeFocused();

	// In one file's own form, what was found is under the cursor.
	const row = main.locator('[data-source]', { hasText: 'diallo-kone-2021.pdf' });
	await row.getByRole('button', { name: /^Choose pages…/ }).press('Enter');
	const typed = row.getByRole('textbox', { name: 'Pages to read' });
	await expect(typed).toBeFocused();
	await row.getByRole('button', { name: 'Find its bibliography' }).press('Enter');
	await expect(typed).toHaveValue('22-25');
	await expect(typed).toBeFocused();
	await row.getByRole('button', { name: 'Read every page' }).press('Enter');
	await expect(typed).toHaveValue('');
	await expect(typed).toBeFocused();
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

test('the references of a text already read and corrected are asked of that text', async ({
	page
}) => {
	const main = await openView(page, 'jobs');
	await main.locator('summary', { hasText: 'Use this text in a new job' }).click();
	await main.getByRole('button', { name: /^Extract its references/ }).click();
	await expect(main.getByRole('heading', { level: 1 })).toHaveText('New job');
	await expect(
		main.getByRole('button', { name: /^Extract bibliographic references/ })
	).toHaveAttribute('aria-pressed', 'true');
	await expect(main.getByText('bulletin-1957-05.txt').first()).toBeVisible();
	await expect(main.getByRole('checkbox', { name: 'BibTeX (.bib)' })).toBeChecked();
});

test('a job of references is listed and filtered as one', async ({ page }) => {
	const main = await openView(page, 'all-jobs', '&bibliography');
	await main.getByRole('combobox', { name: 'Task' }).selectOption('references');
	const rows = main.getByRole('row').filter({ hasText: 'Works cited, two publications' });
	await expect(rows).toHaveCount(1);
	await expect(rows).toContainText('Extract bibliographic references');
});

/** The reference of this number in the review. */
const card = (main: Locator, number: number) =>
	main.getByRole('article', { name: new RegExp(`^Reference ${number}: `) });
/** A page of the strip under the review. */
const turnTo = (main: Locator, page: number) =>
	main.getByRole('button', { name: `Page ${page}`, exact: true }).click();

test('the review shows a reference cut by a page break whole, from either page', async ({
	page
}) => {
	const main = await openView(page, 'review-references');
	await expect(main).toContainText('11 references');
	await expect(main.getByRole('article')).toHaveCount(3);
	const cut = card(main, 3);
	await expect(
		cut.getByRole('textbox', { name: 'Reference 3 as printed', exact: true })
	).toHaveValue('Diallo, A., & Koné, S. (2019). Archives et mémoire.');
	await expect(
		cut.getByRole('textbox', { name: 'Reference 3 as printed, the rest on page 23' })
	).toHaveValue('Revue des études locales, 12(2), 41–58.');
	await expect(cut.getByRole('textbox', { name: 'Pages, reference 3' })).toHaveValue('41–58');

	// The next page prints the rest of it first, and leads back to where it begins.
	await turnTo(main, 23);
	await expect(main).toContainText('The rest of a reference that begins on page 22');
	await expect(main.getByRole('article')).toHaveCount(3);
	await main.getByRole('button', { name: 'Show page 22' }).click();
	await expect(
		cut.getByRole('textbox', { name: 'Reference 3 as printed', exact: true })
	).toBeFocused();

	// Read as one by mistake, it is cut from either page, and put back.
	await turnTo(main, 23);
	await main.getByRole('button', { name: 'Not the same reference' }).click();
	await expect(main).toContainText('12 references');
	await expect(
		card(main, 4).getByRole('textbox', { name: 'Reference 4 as printed' })
	).toBeFocused();
	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(main).toContainText('11 references');

	// A page that could not be read says what is missing, and holds no reference.
	await turnTo(main, 25);
	await expect(main).toContainText('so the works it cites are missing');
	await expect(main.getByRole('article')).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Add a reference' })).toHaveCount(0);
});

test('F goes to the next reference to check, on whatever page, and says why', async ({ page }) => {
	const main = await openView(page, 'review-references');
	await expect(main).toContainText('4 to check');
	await page.keyboard.press('f');
	const dash = card(main, 4);
	const checked = dash.getByRole('button', { name: 'Mark as checked' });
	await expect(checked).toBeFocused();
	await expect(dash.getByRole('list', { name: 'Why to check it' })).toHaveText(
		'Authors: a dash, read as those of the reference before'
	);
	// The dash stays as printed: the names it stands for are said under it, never put in it.
	await expect(dash.getByRole('textbox', { name: 'Authors, reference 4' })).toHaveValue('———');
	await expect(dash).toContainText('read as Diallo, A.; Koné, S.');

	await page.keyboard.press('Enter');
	await expect(dash.getByRole('button', { name: 'Checked', exact: true })).toBeFocused();
	await expect(main).toContainText('3 to check');
	await page.keyboard.press('f');
	await expect(card(main, 6).getByRole('button', { name: 'Mark as checked' })).toBeFocused();
	await page.keyboard.press('f');
	// Page 24: the running head taken for a reference, which is none.
	const head = card(main, 7);
	await expect(head.getByRole('list', { name: 'Why to check it' })).toContainText(
		'Kind of work not known'
	);
	await page.keyboard.press('Shift+F');
	await expect(card(main, 6).getByRole('button', { name: 'Mark as checked' })).toBeFocused();

	// Typed in a field, an f is a letter.
	const title = card(main, 6).getByRole('textbox', { name: 'Title, reference 6' });
	await title.focus();
	await page.keyboard.press('End');
	await page.keyboard.press('f');
	await expect(title).toHaveValue('L’école franco-arabe au Burkina Faso, 1960–2000f');

	// A page marked reviewed has none left to check.
	await turnTo(main, 24);
	await expect(main).toContainText('3 to check');
	await main.getByRole('button', { name: 'Mark as reviewed' }).click();
	await expect(main).toContainText('1 to check');
});

test('two references read as one are split at a word, with the keyboard alone', async ({
	page
}) => {
	const main = await openView(page, 'review-references');
	await turnTo(main, 23);
	const joined = card(main, 6);
	await joined.getByRole('button', { name: 'More for reference 6' }).focus();
	await page.keyboard.press('Enter');
	await page.getByRole('menuitem', { name: 'Split in two…' }).click();
	const words = joined.getByRole('group', { name: 'Words of the reference' });
	await expect(words.getByRole('button', { name: 'S.', exact: true })).toBeFocused();
	// The words are one stop, their arrows going from one to the next, Home and End to the ends.
	await page.keyboard.press('End');
	await expect(words.getByRole('button', { name: 'Niger.' })).toBeFocused();
	await pressTo(page, words.getByRole('button', { name: 'Keita,' }), 'ArrowLeft', 20);
	await page.keyboard.press('Enter');

	await expect(main).toContainText('12 references');
	await expect(joined.getByRole('textbox', { name: 'Reference 6 as printed' })).toHaveValue(
		'Kaboré, S. (2020). L’école franco-arabe au Burkina Faso, 1960–2000. Ouagadougou: Éditions du Faso.'
	);
	const second = card(main, 7).getByRole('textbox', { name: 'Reference 7 as printed' });
	await expect(second).toBeFocused();
	await expect(second).toHaveValue(
		'Keita, B. (2010). Architecture de terre au Mali : un guide. Bamako: Imprimerie du Niger.'
	);
	await expect(joined.getByRole('textbox', { name: 'Authors, reference 6' })).toHaveValue(
		'Kaboré, S.'
	);
	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(main).toContainText('11 references');
	await expect(joined.getByRole('textbox', { name: 'Authors, reference 6' })).toHaveValue(
		'Kaboré, S.; Keita, B.'
	);

	// Escape leaves it whole.
	await joined.getByRole('button', { name: 'More for reference 6' }).click();
	await page.getByRole('menuitem', { name: 'Split in two…' }).click();
	await page.keyboard.press('Escape');
	await expect(joined.getByRole('textbox', { name: 'Reference 6 as printed' })).toBeFocused();
});

test('a reference is corrected, left out, joined and added, each put back', async ({ page }) => {
	const main = await openView(page, 'review-references');
	const first = card(main, 1);
	const title = first.getByRole('textbox', { name: 'Title, reference 1' });
	await title.fill('Financer la mosquée');
	await page.keyboard.press('Enter');
	const back = first.getByRole('button', { name: 'Title: put back what the model read' });
	await expect(back).toBeVisible();
	await expect(main.getByText('Corrected', { exact: true })).toBeVisible();
	await back.click();
	await expect(title).toHaveValue('Financer la mosquée de quartier : une enquête à Pikine');
	await expect(back).toHaveCount(0);

	// An empty part, shown when asked for.
	await expect(first.getByRole('textbox', { name: 'DOI, reference 1' })).toHaveCount(0);
	await first.getByRole('button', { name: '14 empty parts' }).click();
	await first.getByRole('textbox', { name: 'DOI, reference 1' }).fill('10.9999/ba.2019');
	await page.keyboard.press('Enter');
	await first.getByRole('combobox', { name: 'Kind of work, reference 1' }).selectOption('Report');
	await expect(
		first.getByRole('button', { name: 'DOI: put back what the model read' })
	).toBeVisible();
	await first.getByRole('button', { name: '13 empty parts' }).click();
	await expect(first.getByRole('textbox', { name: 'DOI, reference 1' })).toHaveValue(
		'10.9999/ba.2019'
	);

	// The running head: out of the files, and back in them.
	await turnTo(main, 24);
	const head = card(main, 7);
	await head.getByRole('button', { name: 'Leave out' }).click();
	await expect(head).toContainText('Left out of the files');
	await expect(head.getByRole('combobox')).toHaveCount(0);
	await expect(main).toContainText('3 to check');
	await expect(
		page.getByRole('status').filter({ hasText: 'Left out of the files.' })
	).toBeVisible();
	await head.getByRole('button', { name: 'Put back in' }).click();
	await expect(main).toContainText('4 to check');

	// One of its own by mistake: joined to the one before, then cut off again.
	await turnTo(main, 22);
	await card(main, 2).getByRole('button', { name: 'More for reference 2' }).click();
	await page.getByRole('menuitem', { name: 'Join to the reference before' }).click();
	await expect(main).toContainText('10 references');
	const separate = first.getByRole('button', { name: 'Not the same reference' });
	await expect(separate).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(main).toContainText('11 references');

	// One the model missed: typed as printed, then its parts.
	await first.getByRole('button', { name: 'More for reference 1' }).click();
	await page.getByRole('menuitem', { name: 'Add a reference after this one…' }).click();
	await expect(main.getByRole('textbox', { name: 'The reference as printed' })).toBeFocused();
	await page.keyboard.type('Bâ, A. H. (1980). Vie et enseignement de Tierno Bokar. Paris: Seuil.');
	await page.keyboard.press('Enter');
	const added = card(main, 2);
	await expect(added).toContainText('Added by you');
	await expect(added.getByRole('combobox', { name: 'Kind of work, reference 2' })).toBeFocused();
	await expect(main).toContainText('12 references');
	await added.getByRole('button', { name: 'More for reference 2' }).click();
	await page.getByRole('menuitem', { name: 'Remove' }).click();
	await expect(main).toContainText('11 references');
	await expect(
		card(main, 2).getByRole('textbox', { name: 'Reference 2 as printed' })
	).toBeFocused();

	// Leaving with one half typed asks first.
	await main.getByRole('button', { name: 'Add a reference' }).click();
	const words = main.getByRole('textbox', { name: 'The reference as printed' });
	await expect(words).toBeFocused();
	await page.keyboard.type('Zongo, P.');
	const asked: string[] = [];
	page.once('dialog', (dialog) => {
		asked.push(dialog.message());
		void dialog.dismiss();
	});
	await turnTo(main, 23);
	await expect.poll(() => asked.length).toBe(1);
	await expect(words).toHaveValue('Zongo, P.');
	await words.press('Escape');
	await expect(main.getByRole('button', { name: 'Add a reference' })).toBeVisible();
});

test('in a text, the reference pointed at is marked where it stands', async ({ page }) => {
	const main = await openView(page, 'review-references-text');
	const source = main.getByRole('region', { name: 'Source' });
	await expect(source).toContainText('Bibliographie');
	await card(main, 2).hover();
	await expect(source.locator('mark')).toHaveText(/^Touré, A\. \(2019\), Le hajj et l’État/);
	await card(main, 3).getByRole('textbox', { name: 'Reference 3 as printed' }).focus();
	await page.mouse.move(0, 0);
	await expect(source.locator('mark')).toHaveText(/^Traoré, M\. \(2017\)/);
	// None to check here: the job's other document has some, at the page the first is on.
	await expect(main).toContainText('None to check');
	await main.getByRole('button', { name: 'Next document' }).click();
	await expect(main).toContainText('diallo-kone-2021.pdf');
	await expect(card(main, 4)).toBeVisible();
});

test('the job’s page counts the references, leads to those to check, and writes them all', async ({
	page
}) => {
	const main = await openView(page, 'jobs-references');
	const section = main.getByRole('region', { name: 'References' });
	await expect(section).toContainText('14 references read in 2 documents');
	await expect(section).toContainText('1 page not read: what it cites is missing');
	await section.getByRole('combobox', { name: 'Write them as' }).selectOption('ris');
	await section.getByRole('button', { name: 'Export…' }).click();
	await expect(section.getByRole('status')).toContainText('File written, with 14 references.');
	await expect(section.getByRole('status')).toContainText(
		'1 whose date of consultation is not written as the format takes one'
	);
	expect(await page.evaluate(() => window.__kalamuReferencesWritten)).toEqual({
		format: 'ris',
		path: 'C:\\Users\\you\\Documents\\Works cited, two publications references.ris'
	});

	await expect(section).toContainText('4 still to check');
	await section.getByRole('button', { name: 'Check them' }).click();
	await expect(card(main, 4)).toBeVisible();
	await expect(main).toContainText('4 to check');
	await main.getByRole('button', { name: 'Back' }).click();
	await expect(section).toBeVisible();
});
