// Fill descriptions from Zotero (#217): a project's page reads a bibliography file, shows each
// match with what it fills before anything is written, lists what was left, fills the ticked
// matches and takes them back with Undo. What a file holds and how it matches are Rust's, tested
// in `crates/references`; what a fill writes and keeps, in `crates/projects`. The mock reads any
// file chosen as the same BibTeX export.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

async function openDialog(page: Page) {
	await openView(page, 'project');
	await page.getByRole('button', { name: 'Project', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Fill descriptions from Zotero' }).click();
	const dialog = page.getByRole('dialog', { name: 'Fill descriptions from Zotero' });
	await expect(dialog).toBeVisible();
	return dialog;
}

test('a bibliography file is shown matched before anything is filled, then filled and undone', async ({
	page
}) => {
	const dialog = await openDialog(page);
	await expect(dialog).toContainText('Export Collection…');
	await expect(dialog).toContainText('Nothing is sent anywhere');
	await dialog.getByRole('button', { name: 'Choose the file…' }).click();

	await expect(dialog.getByRole('status')).toHaveText(
		'BibTeX file: 5 references, 2 match a document.'
	);
	const matches = dialog.getByRole('region', { name: 'Matches' });
	const bulletin = matches.getByRole('listitem').filter({ hasText: 'Bulletin, May 1957' });
	await expect(bulletin).toContainText('Same file name');
	await expect(bulletin).toContainText(
		'Bulletin des missions, mai 1957 — Société des missions, 1957'
	);
	await expect(bulletin).toContainText('Citation key: societe_bulletin_1957');
	// The repository the project gives every document is replaced for this one, and said so.
	await expect(bulletin).toContainText('Replaces the project’s value for this document');
	const letter = matches.getByRole('listitem').filter({ hasText: 'lettre-gouverneur-1956.jpg' });
	await expect(letter).toContainText('Lettre du gouverneur au commandant de cercle');

	// What was left is said, not guessed.
	await expect(dialog.getByText('1 document fits more than one reference')).toBeVisible();
	await expect(dialog.getByText('1 document with no reference')).toBeVisible();
	await expect(dialog.getByText('1 reference with no document')).toBeVisible();
	await dialog.getByText('1 entry could not be read').click();
	await expect(dialog).toContainText(
		'Entry 5, line 41 (kone_chapitre_2015): a brace or a quote is never closed'
	);

	// Each match is ticked, and can be unticked.
	await letter.getByRole('checkbox').uncheck();
	await expect(dialog.getByRole('button', { name: 'Fill 1 description' })).toBeVisible();
	await letter.getByRole('checkbox').check();
	await dialog.getByRole('button', { name: 'Fill 2 descriptions' }).click();
	await expect(dialog.getByRole('status')).toHaveText('2 descriptions filled.');

	// The letter's title, the file's name until now, is the reference's.
	const table = page.getByRole('table');
	await expect(table.getByText('Lettre du gouverneur au commandant de cercle')).toBeVisible();

	await dialog.getByRole('button', { name: 'Undo' }).click();
	await expect(dialog.getByRole('status')).toHaveText('2 descriptions put back as they were.');
	await dialog.getByRole('button', { name: 'Close' }).click();
	await expect(dialog).toBeHidden();
	await expect(table.getByText('Lettre du gouverneur au commandant de cercle')).toHaveCount(0);
	await expect(table.getByText('lettre-gouverneur-1956', { exact: true })).toBeVisible();
});

test('closing before choosing a file changes nothing', async ({ page }) => {
	const dialog = await openDialog(page);
	await dialog.getByRole('button', { name: 'Cancel' }).click();
	await expect(dialog).toBeHidden();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the button and the dialog are in French', async ({ page }) => {
		await openView(page, 'project');
		await page.getByRole('button', { name: 'Projet', exact: true }).click();
		await page.getByRole('menuitem', { name: 'Remplir les descriptions depuis Zotero' }).click();
		const dialog = page.getByRole('dialog', { name: 'Remplir les descriptions depuis Zotero' });
		await dialog.getByRole('button', { name: 'Choisir le fichier…' }).click();
		await expect(dialog.getByRole('button', { name: 'Remplir 2 descriptions' })).toBeVisible();
		await expect(dialog).toContainText('Même nom de fichier');
	});
});

test('a document filled keeps its reference, which its page shows and forgets', async ({
	page
}) => {
	const dialog = await openDialog(page);
	await dialog.getByRole('button', { name: 'Choose the file…' }).click();
	await dialog.getByRole('button', { name: 'Fill 2 descriptions' }).click();
	await expect(dialog.getByRole('status')).toHaveText('2 descriptions filled.');
	await dialog.getByRole('button', { name: 'Close' }).click();

	const main = page.getByRole('main');
	await main
		.getByRole('table')
		.getByRole('button', { name: 'Bulletin, May 1957', exact: true })
		.click();
	const kept = main.getByText(
		'Reference kept from your library, citation key societe_bulletin_1957'
	);
	await expect(kept).toBeVisible();
	await main.getByRole('button', { name: 'Forget this reference' }).click();
	await expect(kept).toHaveCount(0);
});
