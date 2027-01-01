// Which of a project's documents speak of the researcher's question, against the sample data
// (`?mock`), in both engines: "Which of these speak of my question?" offered for the documents
// chosen, its dialog's default path one box and one button, More choices closed, the documents
// with no text named and left out, the job started with the question over the frozen texts; the
// table filtered by the answer an analysis gave, Keep and Set aside offered only then and kept as
// tags, the analysis exported as one table; nothing of it shown in a project no analysis
// answered; and the same in French.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { onMac, openView } from './helpers.js';
import type { NewJob } from '../src/lib/bindings/NewJob.js';

test.describe.configure({ timeout: 60_000 });

async function open(page: Page, extra = ''): Promise<Locator> {
	await openView(page, 'project', extra);
	const main = page.getByRole('main');
	await expect(main.getByRole('table')).toBeVisible();
	return main;
}

/** The rows of the documents' table, by their titles' buttons. */
function titles(main: Locator): Locator {
	return main.locator('tbody tr td:nth-child(2) button.link');
}

test('the dialog asks one question, leaves out what has no text, and starts the job', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	const bar = main.getByRole('toolbar');
	// Keep and Set aside wait for the table to be filtered by an answer.
	await expect(bar.getByRole('button', { name: 'Keep', exact: true })).toHaveCount(0);
	await main.getByRole('toolbar').getByRole('button', { name: 'More', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Which of these speak of my question?' }).click();

	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	const question = dialog.getByRole('textbox', { name: 'Your research question' });
	await expect(question).toBeFocused();
	await expect(dialog.getByRole('textbox')).toHaveCount(1);
	await expect(dialog.getByText('2 documents will be read.')).toBeVisible();
	await expect(dialog.getByText(/^Left out, not read into text yet: /)).toContainText(
		'lettre-gouverneur-1956'
	);
	await expect(dialog.getByText(/^Model: /)).toBeVisible();
	await expect(dialog.locator('details[data-more]')).not.toHaveAttribute('open', '');
	const start = dialog.getByRole('button', { name: 'Start', exact: true });
	await expect(start).toBeDisabled();

	await question.fill('How associations dealt with the colonial administration');
	await expect(start).toBeEnabled();
	await start.click();
	await expect(dialog).toBeHidden();
	const created = await page.evaluate(() => window.__kalamuCreated as NewJob | undefined);
	expect(created?.task).toBe('analysis');
	// Named in the question's own words, whatever the interface's language (#387).
	expect(created?.name).toMatch(/^How associations dealt/);
	expect(created?.setups[0].preset_id).toBe('analysis.screening');
	expect(created?.setups[0].options.question).toBe(
		'How associations dealt with the colonial administration'
	);
	expect(created?.sources).toHaveLength(2);
	expect(created?.sources.every((s) => s.kind === 'text' && s.derived_from)).toBe(true);
});

test('the estimate prices the model the dialog names, and again when it is changed', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await page.evaluate(() => (window.__kalamuEstimates = []));
	await main.getByRole('toolbar').getByRole('button', { name: 'More', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Which of these speak of my question?' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	const estimated = () =>
		page.evaluate(() => (window.__kalamuEstimates ?? []).map((r) => r.setups[0]?.model));
	await expect(dialog.getByText(/^Model: Gemini Helium/)).toBeVisible();
	await expect.poll(estimated).not.toEqual([]);
	// Every estimate asked for so far is the named model's: none for another default first.
	expect(new Set(await estimated())).toEqual(new Set(['gemini-helium']));

	await dialog.locator('details[data-more] summary').click();
	await dialog.getByRole('combobox', { name: /^Model/ }).click();
	await page.getByRole('option', { name: /^Gemini 3\.5 Flash-Lite/ }).click();
	await expect(dialog.getByText(/^Model: Gemini 3\.5 Flash-Lite/)).toBeVisible();
	await expect.poll(async () => (await estimated()).at(-1)).toBe('gemini-3.5-flash-lite');
});

test('a model on this computer says nothing to pay rather than $0.000', async ({ page }) => {
	// Add a local Ollama server first, then screen with its model in the project.
	await openView(page, 'settings-servers');
	const settingsMain = page.getByRole('main');
	await settingsMain.getByRole('button', { name: 'Add a server' }).click();
	await settingsMain.getByRole('textbox', { name: 'Name' }).fill('Desk');
	await settingsMain.getByRole('textbox', { name: 'Address' }).fill('http://localhost:11434');
	await settingsMain.getByRole('button', { name: 'Connect' }).click();
	await settingsMain.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await settingsMain.getByRole('button', { name: 'Try and add' }).click();
	await settingsMain.getByRole('button', { name: 'Done' }).click();

	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^Missions in French West Africa/ })
		.click();
	const main = page.getByRole('main');
	await expect(main.getByRole('table')).toBeVisible();
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'More', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Which of these speak of my question?' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	await dialog.locator('details[data-more] summary').click();
	await dialog.getByRole('combobox', { name: /^Model/ }).click();
	await page
		.getByRole('listbox', { name: 'Model' })
		.getByRole('group', { name: 'Other servers' })
		.getByRole('option', { name: /^gemma3:12b/ })
		.click();
	await expect(dialog).toContainText('nothing to pay, on this computer');
	await expect(dialog).not.toContainText('$0.000');
});

test('a document too long for the model even in parts is left out, the others read', async ({
	page
}) => {
	const main = await open(page, '&screening-long');
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'More', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Which of these speak of my question?' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	await expect(dialog.getByText('1 document will be read.')).toBeVisible();
	await expect(dialog.getByText(/^Left out, too long for .* even read in parts: /)).toBeVisible();
	await expect(dialog.getByText(/^Estimated cost: /)).toBeVisible();
	await dialog.getByRole('textbox', { name: 'Your research question' }).fill('Associations');
	await dialog.getByRole('button', { name: 'Start', exact: true }).click();
	await expect(dialog).toBeHidden();
	const created = await page.evaluate(() => window.__kalamuCreated as NewJob | undefined);
	expect(created?.sources).toHaveLength(1);
});

test('the table is filtered by an answer, kept or set aside, and exported', async ({ page }) => {
	const main = await open(page);
	await expect(titles(main)).toHaveCount(4);
	const filter = main.getByRole('combobox', { name: 'Filter by an answer' });
	await filter.selectOption({ label: 'Relevant (1)' });
	await expect(titles(main)).toHaveText(['Bulletin, May 1957']);

	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'Keep', exact: true }).click();
	await expect(page.getByText('1 document tagged “Kept”')).toBeVisible();
	await expect(main.locator('tbody').getByRole('button', { name: 'Kept' })).toBeVisible();

	// Set aside takes the other tag's place.
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'Set aside', exact: true }).click();
	const chips = main.locator('tbody .chip.tag');
	await expect(chips.filter({ hasText: 'Set aside' })).toHaveCount(1);
	await expect(chips.filter({ hasText: 'Kept' })).toHaveCount(0);

	// The filter shows some rows; the export writes them all, as its name and tooltip say.
	const exportAll = main.getByRole('button', { name: 'Export the whole table' });
	await expect(exportAll).toHaveAttribute('title', /whatever its answer/);
	await exportAll.click();
	await expect(page.getByText('Table exported, as a spreadsheet and as CSV.')).toBeVisible();
	const exported = await page.evaluate(() => window.__kalamuExportedAnswers);
	expect(exported?.job).toBe('00000000-0000-0000-0000-0000000000s1');
	expect(exported?.path).toMatch(/\.xlsx$/);

	await filter.selectOption({ label: 'Any answer' });
	await expect(titles(main)).toHaveCount(4);
	await expect(main.getByRole('button', { name: 'Export the whole table' })).toHaveCount(0);
});

test('each row shows its answer, reason and passages, kept or set aside by keyboard', async ({
	page
}) => {
	const main = await open(page);
	// Nothing of it before the table is filtered.
	await expect(main.getByRole('button', { name: /^Keep “/ })).toHaveCount(0);
	await main
		.getByRole('combobox', { name: 'Filter by an answer' })
		.selectOption({ label: 'Relevant (1)' });
	// One document shown: its row and the row of its answer under it (#385).
	const row = main.locator('tbody');
	await expect(row.getByText('Relevant', { exact: true })).toBeVisible();
	await expect(
		row.getByText('The bulletin reports the association asking the administration')
	).toBeVisible();
	const passages = row.getByRole('list', { name: 'Passages quoted from “Bulletin, May 1957”' });
	await expect(passages.getByRole('listitem')).toHaveCount(2);
	await expect(passages.getByRole('listitem').first()).toContainText('Page 2');

	// Keep reached from the keyboard: the button before it, then Tab, then Enter.
	const keep = row.getByRole('button', { name: 'Keep “Bulletin, May 1957”' });
	await row.getByRole('button', { name: 'Bulletin, May 1957', exact: true }).focus();
	// On macOS, WebKit's Tab stops at fields only unless the system's keyboard navigation is on,
	// and Option+Tab stops at every control, buttons included.
	const mac = await onMac(page);
	for (let i = 0; i < 6 && !(await keep.evaluate((b) => b === document.activeElement)); i++)
		await page.keyboard.press(mac ? 'Alt+Tab' : 'Tab');
	await expect(keep).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page.getByText('1 document tagged “Kept”')).toBeVisible();
	await expect(keep).toHaveAttribute('aria-pressed', 'true');
	// Set aside takes its place; pressed again, it is taken off.
	const aside = row.getByRole('button', { name: 'Set aside “Bulletin, May 1957”' });
	await aside.click();
	await expect(aside).toHaveAttribute('aria-pressed', 'true');
	await expect(keep).toHaveAttribute('aria-pressed', 'false');
	await aside.click();
	await expect(page.getByText('Tag “Set aside” taken off')).toBeVisible();
	await expect(aside).toHaveAttribute('aria-pressed', 'false');
});

// #385: the answer was laid out inside the Document column, about 100 px wide at 1280 px, a
// narrow strip several screens long beside an empty row.
for (const [width, height] of [
	[1280, 800],
	[640, 560]
] as const) {
	test.describe(`at ${width} × ${height}`, () => {
		test.use({ viewport: { width, height } });

		test('the answer spans the row under its cells, from under the title (#385)', async ({
			page
		}) => {
			const main = await open(page);
			await main
				.getByRole('combobox', { name: 'Filter by an answer' })
				.selectOption({ label: 'Relevant (1)' });
			const table = main.getByRole('table');
			const answer = table.locator('tbody .answer');
			await expect(answer).toBeVisible();
			const box = async (l: Locator) => (await l.boundingBox())!;
			const tableBox = await box(table);
			const documentColumn = await box(
				table.getByRole('columnheader', { name: 'Document', exact: true })
			);
			const title = await box(
				main.getByRole('button', { name: 'Bulletin, May 1957', exact: true })
			);
			const said = await box(answer);
			// Wider than the Document column, starting under the title, inside the table.
			expect(said.width).toBeGreaterThan(documentColumn.width * 1.5);
			expect(Math.abs(said.x - title.x)).toBeLessThan(2);
			expect(said.x + said.width).toBeLessThanOrEqual(tableBox.x + tableBox.width + 1);
			// Below the row's cells, not beside them.
			const cells = await box(table.locator('tbody tr').first());
			expect(said.y).toBeGreaterThanOrEqual(cells.y + cells.height - 1);
			// The answer's cell adds no column the heading does not have: the last heading shown
			// ends where the table does (a narrow window hides two columns).
			const ends = await table
				.locator('thead th')
				.evaluateAll((ths) => Math.max(...ths.map((th) => th.getBoundingClientRect().right)));
			expect(Math.abs(ends - (tableBox.x + tableBox.width))).toBeLessThan(2);
			const cell = await box(table.locator('tr.answer-row td').last());
			expect(Math.abs(cell.x + cell.width - ends)).toBeLessThan(2);
		});
	});
}

/** Changes the interface language in Settings, then comes back to the project's table. */
async function switchLanguage(page: Page, settings: string, general: string, language: string) {
	await page.getByRole('button', { name: settings, exact: true }).click();
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: general, exact: true }).click();
	await main.getByRole('combobox', { name: language }).selectOption({ label: 'Français' });
	await page.getByRole('button', { name: 'Missions in French West Africa' }).first().click();
	await expect(main.getByRole('table')).toBeVisible();
}

test('Keep and Set aside hold when the interface language changes (#240)', async ({ page }) => {
	const main = await open(page);
	await main
		.getByRole('combobox', { name: 'Filter by an answer' })
		.selectOption({ label: 'Relevant (1)' });
	// One document shown: its row and the row of its answer under it (#385).
	const row = main.locator('tbody');
	await row.getByRole('button', { name: 'Keep “Bulletin, May 1957”' }).click();
	await expect(row.getByRole('button', { name: 'Keep “Bulletin, May 1957”' })).toHaveAttribute(
		'aria-pressed',
		'true'
	);

	await switchLanguage(page, 'Settings', 'General', 'Language of the interface');
	await main
		.getByRole('combobox', { name: 'Filtrer selon une réponse' })
		.selectOption({ label: 'Pertinent (1)' });
	// Kept in English reads as kept in French.
	const garder = row.getByRole('button', { name: /^Garder .*Bulletin, May 1957/ });
	const ecarter = row.getByRole('button', { name: /^Écarter .*Bulletin, May 1957/ });
	await expect(garder).toHaveAttribute('aria-pressed', 'true');
	await expect(ecarter).toHaveAttribute('aria-pressed', 'false');

	// Set aside in French: Kept is taken off, one decision tag left, no conflict.
	await ecarter.click();
	await expect(ecarter).toHaveAttribute('aria-pressed', 'true');
	await expect(garder).toHaveAttribute('aria-pressed', 'false');
	const chips = row.locator('.chip.tag');
	await expect(chips.filter({ hasText: 'Écarté' })).toHaveCount(1);
	await expect(chips.filter({ hasText: 'Kept' })).toHaveCount(0);
	await expect(row.getByText('Gardé et écarté', { exact: false })).toHaveCount(0);
});

test('the question is asked again of the documents added since, as it was asked', async ({
	page
}) => {
	// Every document read against it: nothing to ask again.
	let main = await open(page);
	await expect(
		main.getByRole('button', { name: 'Read the new documents against this question' })
	).toHaveCount(0);

	main = await open(page, '&screening-new');
	await expect(
		main.getByText(/^1 document has not been read against “How Catholic and Muslim/)
	).toBeVisible();
	await main.getByRole('button', { name: 'Read the new documents against this question' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	await expect(dialog.getByRole('textbox', { name: 'Your research question' })).toHaveValue(
		'How Catholic and Muslim associations dealt with the colonial administration'
	);
	await expect(dialog.getByText('1 document will be read.')).toBeVisible();
	// The prompt is the one the question was asked with: nothing to say.
	await expect(dialog.getByText(/^The prompt has changed/)).toHaveCount(0);
	await dialog.getByRole('button', { name: 'Start', exact: true }).click();
	await expect(dialog).toBeHidden();
	const created = await page.evaluate(() => window.__kalamuCreated as NewJob | undefined);
	expect(created?.sources).toHaveLength(1);
	expect(created?.setups[0]).toMatchObject({
		provider: 'gemini',
		model: 'gemini-4-carbon',
		preset_id: 'analysis.screening',
		options: {
			question: 'How Catholic and Muslim associations dealt with the colonial administration'
		}
	});
	expect(created?.settings.languages).toEqual({ mode: 'explicit', languages: ['fr'] });
});

test('a document read again since is offered again with the new ones', async ({ page }) => {
	const main = await open(page, '&screening-new&screening-read-again');
	await expect(
		main.getByText(/^1 document has not been read against “How Catholic and Muslim/)
	).toBeVisible();
	await expect(
		main.getByText(
			/^1 document was read again since it was read against “How Catholic and Muslim.*its answer is for the earlier text\.$/
		)
	).toBeVisible();
	await main.getByRole('button', { name: 'Read them against this question' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	await expect(dialog.getByText('2 documents will be read.')).toBeVisible();
});

test('asked again after its prompt was edited, the dialog says the answers stand apart', async ({
	page
}) => {
	const main = await open(page, '&screening-new&screening-prompt-changed');
	await main.getByRole('button', { name: 'Read the new documents against this question' }).click();
	const dialog = page.getByRole('dialog', {
		name: 'Which of these documents speak of my question?'
	});
	await expect(
		dialog.getByText(
			'The prompt has changed since this question was asked. The new answers will be kept apart from the earlier ones, in the filter and in the exported table.'
		)
	).toBeVisible();
});

test('a project no analysis answered shows no filter by an answer', async ({ page }) => {
	const main = await open(page, '&no-screening');
	await expect(main.getByRole('combobox', { name: 'Filter by an answer' })).toHaveCount(0);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the filter shows the answers in French and the dialog asks in French', async ({ page }) => {
		const main = await open(page);
		const filter = main.getByRole('combobox', { name: 'Filtrer selon une réponse' });
		await expect(filter.locator('option')).toHaveText([
			'Toutes les réponses',
			'Pertinent (1)',
			'En partie (1)',
			'Non pertinent (1)',
			'Incertain (1)'
		]);
		await filter.selectOption({ label: 'Incertain (1)' });
		await expect(titles(main)).toHaveText(['Interview with the imam']);
		await main.getByRole('checkbox', { name: 'Sélectionner tous les documents affichés' }).check();
		const bar = main.getByRole('toolbar');
		await expect(bar.getByRole('button', { name: 'Garder', exact: true })).toBeVisible();
		await expect(bar.getByRole('button', { name: 'Écarter', exact: true })).toBeVisible();
		await main.getByRole('toolbar').getByRole('button', { name: 'Plus', exact: true }).click();
		await page.getByRole('menuitem', { name: 'Lesquels parlent de ma question ?' }).click();
		const dialog = page.getByRole('dialog', {
			name: 'Lesquels de ces documents parlent de ma question ?'
		});
		await expect(
			dialog.getByRole('textbox', { name: 'Votre question de recherche' })
		).toBeFocused();
		await expect(dialog.getByText('1 document sera lu.')).toBeVisible();
		await expect(dialog.getByRole('button', { name: 'Lancer', exact: true })).toBeDisabled();
	});
});
