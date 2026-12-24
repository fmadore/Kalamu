// Records (#171) against the sample data (`?mock`), in both engines: an analysis turned into one
// row per entry in Prompts, its fields becoming the columns; and a directory's rows reviewed
// beside its pages, a cell corrected, a row added and removed, a page not read said so, and a
// page marked reviewed, all from the keyboard; and New job drawing such an analysis as it reads.

import { expect, test, type Page } from '@playwright/test';
import { openView, primary } from './helpers.js';

test('an analysis gives one row per entry, its fields becoming the columns', async ({ page }) => {
	await openView(page, 'prompts-analysis');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /People, places and organisations/ }).click();
	const editor = main
		.getByRole('region', { name: 'Columns' })
		.or(main.getByRole('region', { name: 'Fields' }));
	const rows = main.getByRole('checkbox', { name: 'One row per entry' });
	await expect(rows).not.toBeChecked();
	await rows.focus();
	await page.keyboard.press('Space');
	await expect(rows).toBeChecked();

	// The three fields are now the columns, under which entries to read.
	await expect(main.getByRole('heading', { name: 'Columns' })).toBeVisible();
	await expect(main.getByRole('textbox', { name: 'Which entries to read' })).toHaveValue(
		/Every entry on this page/
	);
	const names = editor.getByRole('textbox', { name: 'Name', exact: true });
	await expect(names).toHaveCount(3);
	await expect(names.first()).toHaveValue('People');
	// A column asks for no reason.
	await expect(editor.getByRole('checkbox', { name: 'Ask for a reason' })).toHaveCount(0);

	await main.getByRole('button', { name: 'Add a column' }).click();
	await expect(names).toHaveCount(4);
	await names.last().fill('Address');
	await main.getByRole('button', { name: 'Remove Subjects' }).click();
	await expect(names).toHaveCount(3);
	await expect(names.last()).toHaveValue('Address');

	// Turned off, the columns are the analysis's fields again.
	await rows.focus();
	await page.keyboard.press('Space');
	await expect(main.getByRole('heading', { name: 'Fields' })).toBeVisible();
	await expect(names).toHaveCount(3);
	await expect(main.getByRole('button', { name: 'Save' })).toBeEnabled();
});

test('a page’s rows are corrected, added, removed and reviewed from the keyboard', async ({
	page
}) => {
	await openView(page, 'review-records');
	const main = page.getByRole('main');
	const rows = main.getByRole('region', { name: 'Rows on this page' });
	const table = rows.getByRole('table');
	await expect(table.getByRole('row')).toHaveCount(6);
	await expect(rows).toContainText('5 rows');
	// A ditto mark stands as printed.
	await expect(table.getByRole('textbox', { name: 'Address, row 4' })).toHaveValue('"');

	// A cell typed anew is saved when Enter is pressed, the model's rows kept apart.
	const name = table.getByRole('textbox', { name: 'Name, row 1' });
	await name.focus();
	await name.fill('Abadie (Jean)');
	await page.keyboard.press('Enter');
	await expect(main.getByRole('button', { name: 'Back to model output' })).toBeVisible();
	await expect(name).toHaveValue('Abadie (Jean)');

	// A row added after the second takes the focus; one removed leaves the rest in order.
	await table.getByRole('button', { name: 'Add a row after row 2' }).focus();
	await page.keyboard.press('Enter');
	await expect(table.getByRole('row')).toHaveCount(7);
	await expect(table.getByRole('textbox', { name: 'Name, row 3' })).toBeFocused();
	await page.keyboard.type('Ba (Ousmane)');
	await page.keyboard.press('Tab');
	await expect(table.getByRole('textbox', { name: 'Name, row 3' })).toHaveValue('Ba (Ousmane)');
	await table.getByRole('button', { name: 'Remove row 2' }).click();
	await expect(table.getByRole('row')).toHaveCount(6);
	await expect(table.getByRole('textbox', { name: 'Name, row 2' })).toHaveValue('Ba (Ousmane)');

	// Marked reviewed with the shortcut every review takes.
	await name.focus();
	await page.keyboard.press(`${await primary(page)}+Enter`);
	await expect(
		main.getByRole('button', { name: /Mark as not reviewed|Reviewed/ }).first()
	).toBeVisible();

	// The page cut off has no rows, and says so, and why.
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(rows).toContainText('could not be read');
	await expect(rows).toContainText('The answer stopped at the model’s output limit');
	await expect(rows.getByRole('table')).toHaveCount(0);

	// The next page brings its own rows.
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(rows.getByRole('textbox', { name: 'Name, row 1' })).toHaveValue('Diop (Amadou)');
});

test('a cell typed just before the page is marked reviewed is kept', async ({ page }) => {
	await openView(page, 'review-records');
	const main = page.getByRole('main');
	const cell = (name: string) => main.getByRole('textbox', { name, exact: true });

	// Left for the button: the click ends the typing and marks the page at once.
	await cell('Name, row 1').fill('Abadie (Jean)');
	await main.getByRole('button', { name: 'Mark as reviewed' }).click();
	await expect(main.getByRole('button', { name: /^Reviewed/ })).toBeVisible();
	await expect(cell('Name, row 1')).toHaveValue('Abadie (Jean)');
	await expect(main.getByRole('button', { name: 'Back to model output' })).toBeVisible();

	// Marked from the keyboard with the cell still being typed in.
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await cell('Name, row 1').fill('Diop (Aminata)');
	await page.keyboard.press(`${await primary(page)}+Enter`);
	await expect(main.getByRole('button', { name: /^Reviewed/ })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Back to model output' })).toBeVisible();
	await expect(cell('Name, row 1')).toHaveValue('Diop (Aminata)');
});

test('New job draws a records analysis page by page, one row per entry', async ({ page }) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	const diagram = main.getByRole('figure', { name: /How it works/ });
	await expect(diagram).toContainText('One row of answers per document');

	// The directory reads each page on its own, its columns heading a row per entry.
	await main.getByRole('radio', { name: /^Directory or list, one row per entry/ }).check();
	await expect(diagram).toContainText('Split into pages');
	await expect(diagram).toContainText('One row per entry, with its file, page and place');
	await expect(diagram).not.toContainText('Read whole');
	await expect(diagram).not.toContainText('One row of answers per document');
	// The drawing is decoration, hidden from screen readers: its table is found by its markup.
	await expect(diagram.locator('table.rows th')).toHaveText(['Page', 'Name', 'Occupation']);
});

test('New job ticks the spreadsheet for a records analysis, a choice made by hand kept', async ({
	page
}) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	const sheet = main.getByRole('checkbox', { name: 'Spreadsheet for Excel (.xlsx)' });
	const analyses = main.getByRole('radiogroup', { name: 'Which analysis should the model make?' });
	const directory = analyses.getByRole('radio', { name: /^Directory or list, one row per entry/ });
	const other = analyses.getByRole('radio').first();
	await expect(sheet).not.toBeChecked();

	// Records are read for their table: choosing them ticks it, leaving them takes the tick back.
	await directory.check();
	await expect(sheet).toBeChecked();
	await other.check();
	await expect(sheet).not.toBeChecked();

	// Unticked by hand, it stays unticked while the records stay chosen.
	await directory.check();
	await expect(sheet).toBeChecked();
	await sheet.uncheck();
	await expect(sheet).not.toBeChecked();

	// Ticked by hand before, it stays ticked on leaving them.
	await other.check();
	await sheet.check();
	await directory.check();
	await other.check();
	await expect(sheet).toBeChecked();
});

// #54: a register read with the page before.
test('a page read with the page before shows the entry it continues and what was inferred', async ({
	page
}) => {
	await openView(page, 'review-records');
	const main = page.getByRole('main');
	const rows = main.getByRole('region', { name: 'Rows on this page' });
	await expect(rows).toContainText('First page of the document: there is no page before.');
	const next = main.getByRole('button', { name: 'Next', exact: true });
	await next.click();
	await next.click();
	await expect(rows).toContainText('The page before could not be read: this page was read alone.');
	await next.click();

	// The fourth page continues the third's last entry; a ditto mark keeps its place, the
	// address it stands for beside it with the words it comes from.
	await expect(rows).toContainText('Read with the last entry of the page before.');
	await expect(rows).toContainText('1 inferred value was left out');
	await expect(rows).toContainText('Continues the last entry of page 3');
	const table = rows.getByRole('table');
	await expect(table.getByRole('textbox', { name: 'Address, row 2' })).toHaveValue('do.');
	await expect(table).toContainText('Inferred: 8, rue Blanchot, from page 3: “8, rue Blanchot”');

	// Not a continuation, said by the researcher and kept apart from the model's answer.
	await rows.getByRole('button', { name: 'Not a continuation' }).click();
	await expect(rows).not.toContainText('Continues the last entry of page 3');
	await expect(main.getByRole('button', { name: 'Back to model output' })).toBeVisible();
	await expect(
		rows.getByRole('button', { name: 'Mark as continuing the page before' })
	).toBeVisible();

	// A value inferred is removed; the cell as written stays.
	await table.getByRole('button', { name: 'Remove the value inferred for Address, row 2' }).click();
	await expect(table).not.toContainText('Inferred');
	await expect(table.getByRole('textbox', { name: 'Address, row 2' })).toHaveValue('do.');
});

test('New job offers to read each page with the page before for records only', async ({ page }) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	const box = main.getByRole('checkbox', { name: 'Read each page with the page before' });
	await expect(box).toHaveCount(0);
	await main.getByRole('radio', { name: /^Directory or list, one row per entry/ }).check();
	await expect(box).not.toBeChecked();
	await expect(main.getByRole('heading', { name: 'Entries that run over a page' })).toBeVisible();
	await box.check();
	await expect(box).toBeChecked();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('why a page failed is said in French, the English sentence stored left unshown', async ({
		page
	}) => {
		await openView(page, 'review-records');
		const main = page.getByRole('main');
		await main.getByRole('button', { name: 'Suivant', exact: true }).click();
		const rows = main.getByRole('region', { name: 'Lignes de cette page' });
		await expect(rows).toContainText(
			'La réponse s’est arrêtée à la limite de sortie du modèle avant d’être complète.'
		);
		await expect(rows).not.toContainText('output limit');
	});
});

test('a long value is read whole in its cell', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	await openView(page, 'review-records');
	const cell = page.getByRole('main').getByRole('textbox', { name: 'Address, row 1' });
	await cell.fill('Avenue William-Ponty, angle de la rue Félix-Faure, maison Maurel et Prom');
	await page.keyboard.press('Enter');
	await expect(cell).toHaveValue(/Maurel et Prom$/);
	const cut = await cell.evaluate((el) => [
		el.scrollWidth - el.clientWidth,
		el.scrollHeight - el.clientHeight
	]);
	expect(Math.max(...cut)).toBeLessThanOrEqual(1);
});
