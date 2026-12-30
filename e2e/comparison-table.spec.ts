// The comparison table of a literature review (#675), against the invented publications of
// `?literature` (src/lib/dev/mockLiterature.ts): what became of each told apart and adding up;
// an archive its authors used told from one they discuss; an answer opened with its passages,
// and its review at one of them; a reading chosen among two; the documents left to read taken to
// the reviewed selection; the files asked for as the table is filtered. What is compared is
// Rust's, tested in `crates/projects/src/tests/matrix.rs` and through the command line
// (`crates/cli/src/tests/matrix.rs`).

import { expect, test, type Locator, type Page } from '@playwright/test';
import type { MatrixAsk } from '../src/lib/bindings/MatrixAsk.js';
import { heldBack, onMac, openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

const open = (page: Page, extra = '') => openView(page, 'matrix', `&literature${extra}`);

const row = (main: Locator, words: string | RegExp) =>
	main.locator('tr[data-row]').filter({ hasText: words });
/** A document's answer in a column, by the column's key. */
const answer = (main: Locator, document: string, key: string) =>
	row(main, document).locator(`button[data-opens*='"column":"evidence.${key}"']`);
const opened = (main: Locator) => main.locator('#comparison-opened');
const found = (main: Locator) => main.locator('.table-filters').getByRole('status');
const state = (main: Locator, name: string) =>
	main
		.getByRole('group', { name: 'Show only the documents' })
		.getByRole('checkbox', { name: new RegExp(`^${name} \\d+$`) });
const asks = (page: Page) =>
	page.evaluate(() => window.__kalamuCompared ?? []) as Promise<
		{ cmd: string; ask: MatrixAsk; profile?: string | null; path: string }[]
	>;
const withAnswer = (main: Locator) => main.getByRole('combobox', { name: 'With the answer…' });

test('what became of each publication is told apart, and adds up', async ({ page }) => {
	const main = await open(page);
	await expect(main.getByRole('heading', { name: 'Comparison table' })).toBeVisible();
	await expect(found(main)).toHaveText('12 documents');
	const said = await main
		.getByRole('group', { name: 'Show only the documents' })
		.locator('label')
		.allInnerTexts();
	const counts = Object.fromEntries(
		said.map((words) => {
			const [, name, n] = /^\s*(.*?)\s*(\d+)\s*$/s.exec(words)!;
			return [name, Number(n)];
		})
	);
	expect(counts).toEqual({
		Read: 9,
		'Reading to choose': 1,
		Failed: 1,
		'Not read': 1,
		'Incomplete text': 1,
		'Input changed': 1,
		'Earlier prompt': 1,
		'Not reviewed': 7,
		Reviewed: 2
	});
	expect(counts.Read + counts['Reading to choose'] + counts.Failed + counts['Not read']).toBe(12);
	expect(counts['Not reviewed'] + counts.Reviewed).toBe(counts.Read);

	// Each says which it is where its answers would be, never with an empty cell.
	await expect(row(main, 'Fall 2012')).toContainText('Page 7 missing');
	await expect(row(main, 'Touré 2019')).toContainText('Input changed');
	await expect(row(main, 'Kaboré 2020')).toContainText('This analysis has not read it.');
	await expect(row(main, 'Sylla 2015')).toContainText('“Literature review” could not read it.');
	await expect(row(main, 'Traoré 2017')).toContainText('Read 2 times. Choose the reading');
	await expect(answer(main, 'Diallo and Koné 2021', 'limitations')).toHaveText('Not asked');
	await expect(answer(main, 'Mensah 2014', 'central_argument')).toHaveText('No answer');
	await expect(main.getByRole('columnheader', { name: /Central argument/ })).toContainText(
		'Worded differently before'
	);

	// The one set aside is not compared, until it is asked for.
	await expect(row(main, 'Keita 2010')).toHaveCount(0);
	await main.getByRole('combobox', { name: 'Your decision' }).selectOption('all');
	await expect(found(main)).toHaveText('14 documents');
	await expect(row(main, 'Keita 2010')).toContainText('Set aside');
});

test('an archive the authors used is told from one they only discuss', async ({ page }) => {
	const main = await open(page);
	const archives = answer(main, 'Mensah 2014', 'sources_and_data');
	await expect(archives).toContainText('Only discussed');
	await withAnswer(main).selectOption({ label: 'Archives (6)' });
	await expect(found(main)).toHaveText('6 of 12 documents');
	await expect(row(main, 'Mensah 2014')).toHaveCount(1);
	// Both of one source: Ndiaye's interviews are another's, and Mensah's archives the book's.
	await withAnswer(main).selectOption({ label: 'Used by the authors (8)' });
	await expect(found(main)).toHaveText('5 of 12 documents');
	await expect(row(main, 'Mensah 2014')).toHaveCount(0);
	await expect(row(main, 'Diallo and Koné 2021')).toHaveCount(1);
	await expect(main.getByText('looked for in one and the same entry')).toBeVisible();
	await main.getByRole('button', { name: 'Stop asking for “Role: Used by the authors”' }).click();
	await expect(found(main)).toHaveText('6 of 12 documents');

	await main.getByRole('button', { name: 'Show them all' }).click();
	await expect(found(main)).toHaveText('12 documents');
	await state(main, 'Reviewed').check();
	await expect(found(main)).toHaveText('2 of 12 documents');
	await state(main, 'Reviewed').uncheck();
	await main.getByRole('textbox', { name: 'Find in the table' }).fill('trésorieres');
	await expect(found(main)).toHaveText('1 of 12 documents');
	await expect(row(main, 'Cissé and Barry 2016')).toHaveCount(1);
	await main.getByRole('textbox', { name: 'Find in the table' }).fill('zzz');
	await expect(main.getByText('No document matches.')).toBeVisible();
	await main.getByRole('button', { name: 'Show them all' }).click();
	await expect(main.getByRole('textbox', { name: 'Find in the table' })).toHaveValue('');
	await expect(found(main)).toHaveText('12 documents');
});

test('an answer opens with its passages, and its review at one of them', async ({ page }) => {
	const main = await open(page);
	const cell = answer(main, 'Ba 2019', 'sources_and_data');
	await cell.click();
	await expect(cell).toHaveAttribute('aria-expanded', 'true');
	await expect(opened(main)).toContainText('Les registres de cotisation de trois comités');
	await expect(opened(main)).toContainText('1 more answer is set apart in the review');
	// Never said to be checked: nobody confirmed it.
	await expect(opened(main)).not.toContainText(/verified|confirmed/i);
	await opened(main)
		.getByRole('button', { name: /^Show in the text of its review/ })
		.nth(2)
		.click();
	const field = main.locator('[data-field="sources_and_data"]');
	await expect(field).toHaveClass(/opened/);
	await expect(main.locator('mark, .span').filter({ hasText: 'Les registres' })).toBeVisible();
	await expect(field.locator('[data-entry="2"]')).toBeInViewport();

	// Back finds the table as it was, its answer still open.
	await main.getByRole('button', { name: 'Back', exact: true }).click();
	await expect(opened(main)).toContainText('Les registres de cotisation');
	await opened(main).getByRole('button', { name: 'Close' }).click();
	await expect(opened(main)).toHaveCount(0);
	await expect(cell).toBeFocused();
});

test('an answer that is missing, or shows no passage, says what it is worth', async ({ page }) => {
	const main = await open(page);
	await answer(main, 'Mensah 2014', 'central_argument').click();
	await expect(opened(main)).toContainText('That is not a finding');
	await answer(main, 'Diallo and Koné 2021', 'limitations').click();
	await expect(opened(main)).toContainText('did not ask this');
	await expect(opened(main)).toContainText(/It was asked with the prompt of .*, changed since\./);
	await answer(main, 'Ouattara 2022', 'type').click();
	await expect(opened(main)).toContainText('names no passage of the text');
	await answer(main, 'Touré 2019', 'central_argument').click();
	const since = opened(main).getByText(
		'The text has been corrected here since the analysis read it.'
	);
	await expect(since).toBeVisible();
	// On one line: the table's narrow column of checkboxes is not what sets its width.
	expect((await since.boundingBox())!.height).toBeLessThan(30);
	await expect(answer(main, 'Sow 2015', 'findings')).toContainText('Corrected by you');
});

test('the answers are gone through by the keyboard', async ({ page }) => {
	const main = await open(page);
	const first = answer(main, 'Diallo and Koné 2021', 'type');
	// One stop a row, whatever its columns.
	await expect(
		row(main, 'Diallo and Koné 2021').locator('td.cell button[tabindex="0"]')
	).toHaveCount(1);
	await first.focus();
	await page.keyboard.press('ArrowRight');
	await expect(answer(main, 'Diallo and Koné 2021', 'central_argument')).toBeFocused();
	// Down the column, past the one that could not be read.
	await page.keyboard.press('ArrowDown');
	await expect(answer(main, 'Ouattara 2022', 'central_argument')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(opened(main)).toContainText('Foreign money follows a building site');
	await page.keyboard.press('Escape');
	await expect(opened(main)).toHaveCount(0);
	await expect(answer(main, 'Ouattara 2022', 'central_argument')).toBeFocused();
	await page.keyboard.press('End');
	await expect(answer(main, 'Ouattara 2022', 'limitations')).toBeFocused();
	await expect(answer(main, 'Ouattara 2022', 'limitations')).toBeInViewport();
});

test('a reading is chosen among two, for one document or for all', async ({ page }) => {
	const main = await open(page);
	const traore = row(main, 'Traoré 2017');
	await main.getByRole('combobox', { name: 'Several readings' }).selectOption({
		label: 'Gemini 3.8 Flash, the newest prompt (1)'
	});
	await expect(traore).toContainText('Gemini 3.8 Flash');
	await expect(answer(main, 'Traoré 2017', 'central_argument')).toHaveText('No answer');
	await main.getByRole('combobox', { name: 'Several readings' }).selectOption('');
	await traore.getByRole('button', { name: /^Make preferred: Gemini 4 Carbon/ }).click();
	await expect(answer(main, 'Traoré 2017', 'central_argument')).toContainText('Young people');
	await expect(traore.getByRole('button', { name: /^Open the review/ })).toBeFocused();
	// Nothing is left to choose, and the other reading stays a step away.
	await expect(main.getByRole('combobox', { name: 'Several readings' })).toHaveCount(0);
	await traore.getByRole('button', { name: /^1 other reading of/ }).click();
	const readings = opened(main).getByRole('listitem');
	await expect(readings.nth(0)).toContainText('In the table');
	await expect(readings.nth(0)).toContainText('Preferred');
	await readings
		.nth(1)
		.getByRole('button', { name: /^Make preferred/ })
		.click();
	await expect(answer(main, 'Traoré 2017', 'central_argument')).toHaveText('No answer');
});

test('two analyses stand side by side, in the columns chosen, from one opening to the next', async ({
	page
}) => {
	const main = await open(page);
	const analyses = main.getByRole('group', { name: 'Analyses compared' });
	// The last one shown stays.
	await expect(analyses.getByRole('checkbox', { name: /^Evidence/ })).toBeDisabled();
	await analyses.getByRole('checkbox', { name: /^Reading grid/ }).check();
	await expect(main.getByRole('columnheader', { name: 'Reading grid' })).toBeVisible();
	await expect(row(main, 'Ouattara 2022')).toContainText('“Reading grid” has not read it yet.');
	await main.getByRole('button', { name: 'Columns (10)' }).click();
	const columns = main.getByRole('group', { name: 'Columns shown' });
	await columns.getByRole('checkbox', { name: /^Type/ }).uncheck();
	await columns.getByRole('checkbox', { name: /^Period studied/ }).uncheck();
	await expect(main.getByRole('columnheader', { name: 'Type' })).toHaveCount(0);
	await main.getByRole('combobox', { name: 'Sort by' }).selectOption({ label: 'Year' });
	await expect(main.locator('tr[data-row="0"]')).toContainText('Fall 2012');

	// Left for another section, then back to it.
	await main.getByRole('button', { name: 'Dictionary' }).click();
	await main.getByRole('button', { name: 'Comparison table' }).click();
	await expect(main.locator('tr[data-row="0"]')).toContainText('Fall 2012');
	await expect(main.getByRole('columnheader', { name: 'Reading grid' })).toBeVisible();
	await main.getByRole('button', { name: 'Columns (8 of 10)' }).click();
	await main.getByRole('button', { name: 'Show every column' }).click();
	await expect(main.getByRole('columnheader', { name: 'Type' })).toHaveCount(1);
});

test('what is left to read goes to the reviewed selection, these documents alone', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Read these 3…' }).click();
	await expect(main.getByText('Only the 3 documents chosen in the comparison table')).toBeVisible();
	await expect(main.getByLabel('Saved pipeline').locator('option:checked')).toHaveText(
		'Literature review'
	);
	await expect(main.getByRole('status')).toContainText('3 documents: 3 kept');
	await main.getByRole('button', { name: 'Continue with 3 documents' }).click();
	await expect
		.poll(() => page.evaluate(() => window.__kalamuApproved?.[0].ask.documents?.length))
		.toBe(3);
	expect(await page.evaluate(() => window.__kalamuApproved?.[0].pipeline)).toBe('pipeline-2');
});

test('without a pipeline that asks the same, its set-up is saved as one first', async ({
	page
}) => {
	const main = await open(page);
	const analyses = main.getByRole('group', { name: 'Analyses compared' });
	await analyses.getByRole('checkbox', { name: /^Reading grid/ }).check();
	const asked: string[] = [];
	page.on('dialog', (d) => {
		asked.push(d.message());
		void (asked.length === 1 ? d.dismiss() : d.accept());
	});
	// Two analyses each have some left: each button says whose they are.
	const read = main.getByRole('button', { name: /^Read these \d+… \(Reading grid\)$/ });
	await read.click();
	await expect.poll(() => asked.length).toBe(1);
	expect(asked[0]).toContain('Save the set-up of “Reading grid” as a pipeline');
	await expect(main.getByRole('heading', { name: 'Comparison table' })).toBeVisible();
	await read.click();
	await expect(main.getByLabel('Saved pipeline').locator('option:checked')).toHaveText(
		'Reading grid'
	);
	// Every document again, once the researcher asks for them.
	await main.getByRole('button', { name: 'Take every document' }).click();
	await expect(main.getByRole('status')).toContainText('14 documents: 12 kept');
	await expect(main.getByLabel('Documents of')).toBeVisible();
});

test('a memo on a document is written under it, and counted', async ({ page }) => {
	const main = await open(page);
	const memos = row(main, 'Sow 2015').getByRole('button', { name: /Memos? on|memo:/ });
	await expect(memos).toHaveText('Add a memo');
	await memos.click();
	await expect(opened(main).getByRole('textbox', { name: 'Title' })).toBeFocused();
	await page.keyboard.type('Listening groups');
	// Another answer opened would lose it: it is asked about.
	page.once('dialog', (d) => void d.dismiss());
	await answer(main, 'Sow 2015', 'type').click();
	await expect(opened(main).getByRole('textbox', { name: 'Title' })).toHaveValue(
		'Listening groups'
	);
	await opened(main).getByRole('button', { name: 'Save memo' }).click();
	await expect(memos).toHaveText('1 memo');
	await expect(opened(main)).toContainText('Listening groups');
});

test('what is exported is what is shown', async ({ page }) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Columns (5)' }).click();
	await main.getByRole('checkbox', { name: /^Type/ }).uncheck();
	await withAnswer(main).selectOption({ label: 'Press or media (2)' });
	await expect(found(main)).toHaveText('2 of 12 documents');
	const menu = main.getByRole('button', { name: 'Export', exact: true });
	await menu.click();
	await page.getByRole('menuitem', { name: 'Comparison table…' }).click();
	await expect(page.getByText('Comparison table exported.')).toBeVisible();
	await menu.click();
	await page.getByRole('menuitem', { name: 'Supporting passages…' }).click();
	await expect(page.getByText('Supporting passages exported.')).toBeVisible();
	await menu.click();
	await page
		.getByRole('menuitem', { name: /^With the profile/ })
		.first()
		.click();
	await expect.poll(async () => (await asks(page)).length).toBe(3);
	const [table, passages, profile] = await asks(page);
	expect(table.cmd).toBe('export_answer_matrix');
	expect(table.profile).toBeNull();
	expect(table.ask.columns).toEqual({ kind: 'but', columns: ['evidence.type'] });
	expect(table.ask.filter?.answers).toEqual([
		{ of: 'evidence.sources_and_data.kind', value: 'Press or media' }
	]);
	expect(table.path).toMatch(/\.xlsx$/);
	expect(passages).toMatchObject({ cmd: 'export_matrix_evidence', ask: table.ask });
	expect(profile).toMatchObject({ cmd: 'export_answer_matrix', ask: table.ask });
	expect(profile.profile).toBeTruthy();
	expect(profile.path).toMatch(/\.json$/);
});

test('without an analysis there is no table, and the section says what makes one', async ({
	page
}) => {
	const main = await openView(page, 'project');
	await main.getByRole('button', { name: 'Comparison table' }).click();
	// The sample project's one analysis, by two models: a reading to choose.
	await expect(row(main, 'Bulletin, May 1957')).toContainText('Read 2 times');
	await main.getByRole('combobox', { name: 'Documents of' }).selectOption({ label: 'Letters' });
	await expect(main.getByText('No analysis has read these documents yet.')).toBeVisible();
	await expect(main.getByRole('combobox', { name: 'Documents of' })).toBeVisible();
	await main.getByRole('button', { name: 'Continue with the reviewed selection' }).click();
	await expect(
		main.getByRole('heading', { name: 'Continue with the reviewed selection' })
	).toBeVisible();
});

test('a table that cannot be read says so, and what is chosen can be changed', async ({ page }) => {
	const main = await open(page);
	await expect(found(main)).toHaveText('12 documents');
	const letGo = await heldBack(page, 'answer_matrix', 'fails');
	await main.getByRole('combobox', { name: 'Your decision' }).selectOption('all');
	await expect(main.getByRole('alert')).toBeVisible();
	// Not the last one, which answers what was chosen before.
	await expect(main.locator('tr[data-row]')).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Export', exact: true })).toHaveCount(0);
	await letGo();
	await main.getByRole('combobox', { name: 'Your decision' }).selectOption('kept');
	await expect(main.getByRole('alert')).toHaveCount(0);
	await expect(found(main)).toHaveText('12 documents');
	await expect(row(main, 'Ba 2019')).toHaveCount(1);
});

for (const locale of ['fr-FR', 'en-US']) {
	test.describe(`at 1280 × 800, in ${locale}`, () => {
		test.use({ locale, viewport: { width: 1280, height: 800 } });
		test('the first document is there without scrolling', async ({ page }) => {
			test.skip(await onMac(page), 'the measures are those of the other systems’ fonts');
			const main = await open(page);
			await page.evaluate(() => document.fonts.ready);
			const sections = await page.locator('nav.sections').boundingBox();
			expect(sections!.height).toBeLessThan(100);
			const top = await main.locator('tr[data-row="0"]').boundingBox();
			expect(top!.y).toBeLessThan(680);
		});
	});
}
