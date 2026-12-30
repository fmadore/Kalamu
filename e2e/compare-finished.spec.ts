// Compare with another model, from finished work (#361), against the sample data
// (src/lib/dev/mockSample.ts): from a finished job of three letters (`?letters`), two of them
// corrected or reviewed, the dialog offers those two first, says what it costs and that the
// earlier model's pages cost nothing, and makes, starts and opens the comparison, whose scores
// say what they are measured against; the same model asked the same keeps Start off, and says how
// to ask it otherwise; a dialog opens on a model the job has not used, even one that cannot run
// yet; a job's menu, in the sidebar and on the Jobs page, opens the same dialog; and a
// project's selection offers it when one job read the documents, and says why not otherwise.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

type Asked = { cmd: string; args: Record<string, unknown> }[];
const asked = (page: Page) =>
	page.evaluate(() => (window as unknown as { __kalamuSample?: Asked }).__kalamuSample ?? []);

const LETTERS = 'Letters 1957';

async function openLetters(page: Page, extra = ''): Promise<void> {
	await openView(page, 'new', `&letters${extra}`);
	await page
		.getByRole('button', { name: new RegExp(LETTERS) })
		.first()
		.click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(LETTERS);
}

test('from a finished job, the corrected documents are compared and the scores say against what', async ({
	page
}) => {
	await openLetters(page);
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toBeVisible();
	await expect(dialog).toContainText('Only the new model is paid for');

	// The documents corrected or reviewed first, every document the other choice.
	const reviewed = dialog.getByRole('radio', {
		name: 'Only the documents you corrected or reviewed (2)'
	});
	await expect(reviewed).toBeChecked();
	await expect(dialog.getByRole('radio', { name: 'Every document (3)' })).not.toBeChecked();
	await expect(dialog).toContainText(
		'Scored against the 7 pages you corrected or marked as reviewed, in 2 documents.'
	);
	await expect(dialog.getByText(/^About \$\d+\.\d+ for /)).toBeVisible();
	await expect(dialog).toContainText(
		'The results of Gemini Helium cost nothing: they come from what Kalamu kept.'
	);
	const priced = (await asked(page)).filter((a) => a.cmd === 'compare_estimate').at(-1);
	expect((priced?.args.asked as { documents: unknown }).documents).toEqual({ kind: 'reviewed' });

	// Every document: priced again over the three.
	await dialog.getByRole('radio', { name: 'Every document (3)' }).check();
	await expect
		.poll(async () => {
			const last = (await asked(page)).filter((a) => a.cmd === 'compare_estimate').at(-1);
			return (last?.args.asked as { documents: unknown }).documents;
		})
		.toEqual({ kind: 'all' });
	await dialog.getByRole('radio', { name: /^Only the documents/ }).check();

	await dialog.getByRole('button', { name: 'Start' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(`${LETTERS} (compared)`);
	const made = (await asked(page)).find((a) => a.cmd === 'compare_job');
	const chosen = made?.args.asked as { job: string; model: string; documents: unknown };
	expect(chosen.job).toBe('00000000-0000-0000-0000-0000000000l1');
	expect(chosen.model).not.toBe('gemini-helium');
	expect(chosen.documents).toEqual({ kind: 'reviewed' });

	// Its scores, against the corrections frozen from the letters, the earlier job a link.
	const main = page.getByRole('main');
	await expect(main).toContainText(
		/Measured against the text you corrected or marked as reviewed in “Letters 1957”, as it stood on .+: 7 pages of 2 documents, 3 of them corrected\./
	);
	await expect(main).toContainText(
		'1 page of the text you corrected or marked as reviewed could not be scored'
	);
	await expect(main).toContainText(
		'This model cut 1 document otherwise, so it was scored over the whole document.'
	);
	await main.getByRole('button', { name: LETTERS, exact: true }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(LETTERS);
});

test('a comparison of a comparison names each job its reference comes from', async ({ page }) => {
	await openLetters(page, '&finishes');
	/** Compares the job shown with the model the dialog opens on. */
	const compare = async (name: string) => {
		await page.getByRole('button', { name: 'Compare with another model' }).click();
		const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
		await dialog.getByRole('button', { name: 'Start' }).click();
		await expect(page.getByRole('heading', { level: 1 })).toHaveText(name);
	};
	await compare(`${LETTERS} (compared)`);
	// A page corrected in it since: the next one is measured against both jobs' corrections.
	await compare(`${LETTERS} (compared) (compared)`);
	const main = page.getByRole('main');
	await expect(main).toContainText(
		'Measured against the text you corrected or marked as reviewed in 2 jobs: 8 pages of 2 documents, 4 of them corrected.'
	);
	const from = main.getByRole('listitem').filter({ hasText: 'as it stood on' });
	await expect(from).toHaveText([
		/^“\s*Letters 1957\s*”, as it stood on .+: 7 pages of 2 documents, 3 of them corrected\.$/,
		/^“\s*Letters 1957 \(compared\)\s*”, as it stood on .+: 1 page of 1 document, 1 of them corrected\.$/
	]);
	await from.nth(1).getByRole('button').click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(`${LETTERS} (compared)`);
});

/** The provider chosen in the dialog, models listed by provider, then its model. */
async function chooseModel(page: Page, provider: string, model: RegExp): Promise<void> {
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	const listed = dialog.getByRole('combobox', { name: 'Provider' });
	if (!(await listed.isVisible())) {
		await dialog.getByRole('button', { name: 'Provider', exact: true }).click();
	}
	await listed.selectOption({ label: provider });
	await dialog.getByRole('combobox', { name: 'Model' }).click();
	await page.getByRole('option', { name: model }).click();
}

test('the same model asked the same is not compared, and asked otherwise is', async ({ page }) => {
	await openLetters(page);
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	// The model the letters were read with, chosen again: said, and Start waits.
	await chooseModel(page, 'Google Gemini', /^Gemini Helium/);
	await expect(dialog).toContainText(
		'This model has read these documents already. To compare it with itself, change its prompt or thinking under Other settings.'
	);
	const start = dialog.getByRole('button', { name: 'Start' });
	await expect(start).toBeDisabled();

	// More thinking: another set-up of the same model.
	const thinking = dialog.getByRole('combobox', { name: 'Thinking' });
	await expect(thinking).toBeVisible();
	const levels = await thinking.locator('option').allTextContents();
	const other = levels.find((l) => !l.includes('(suggested)'));
	expect(other).toBeDefined();
	await thinking.selectOption({ label: other! });
	await expect(dialog.getByText(/^This model has read these documents already/)).toHaveCount(0);
	await start.click();
	await expect(dialog).toHaveCount(0);
	const made = (await asked(page)).filter((a) => a.cmd === 'compare_job').at(-1);
	const chosen = made?.args.asked as { model: string; reasoning: string | null };
	expect(chosen.model).toBe('gemini-helium');
	expect(chosen.reasoning).toBeTruthy();
});

test('with every model that runs here in the job, the dialog opens on one it has not used', async ({
	page
}) => {
	// The letters read by Tesseract, no key saved and nothing else downloaded (#607).
	await openLetters(page, '=tesseract&keys=none&offline=none');
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	const start = dialog.getByRole('button', { name: 'Start' });
	await expect(dialog).toContainText('Add a Google Gemini key in Settings to use it.');
	await expect(dialog.getByText(/^This model has read these documents already/)).toHaveCount(0);
	await expect(start).toBeDisabled();

	// Tesseract chosen all the same has no prompt or thinking to change: nothing to compare.
	await chooseModel(page, 'Tesseract (on this computer)', /^Tesseract 5/);
	await expect(dialog).toContainText(
		'This model has read these documents already, and it has no prompt or thinking to change. Choose another model.'
	);
	await expect(start).toBeDisabled();
	await expect(dialog.getByText('Other settings')).toHaveCount(0);

	// An offline model says that it is still to download, and leads there.
	await chooseModel(page, 'OCR models (on this computer)', /^LightOnOCR-3 1B/);
	await expect(dialog).toContainText('This offline model has not been downloaded yet.');
	await expect(start).toBeDisabled();
});

test('pages no longer kept and a model no longer served are said before Start', async ({
	page
}) => {
	await openLetters(page, '&read-again&retired');
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toContainText(
		'Gemini Helium is no longer served by its provider: its results come only from what Kalamu kept.'
	);
	await expect(dialog).toContainText(
		'2 pages read before are no longer kept, or lack something: a model still served reads them again'
	);
});

test('a finished job with nothing corrected compares every document, without error rates', async ({
	page
}) => {
	// The sample analysis: one document, nothing scored; the bulletin read twice has one page
	// corrected.
	await openView(page, 'new', '&letters');
	await page
		.getByRole('button', { name: /Bulletin, May 1957/ })
		.first()
		.click();
	await page.getByRole('button', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog.getByRole('radio')).toHaveCount(0);
	await expect(dialog).toContainText(
		'Scored against the 1 page you corrected or marked as reviewed, in 1 document.'
	);
	await dialog.getByRole('button', { name: 'Cancel' }).click();
	await expect(dialog).toHaveCount(0);
});

test('a project’s selection is compared when one job read it, and says why not otherwise', async ({
	page
}) => {
	await openView(page, 'project');
	const main = page.getByRole('main');
	await expect(main.getByRole('table')).toBeVisible();
	const row = (title: string) => main.getByRole('row').filter({ hasText: title });
	await row('Bulletin, May 1957').getByRole('checkbox').check();
	await row('Interview with the imam').getByRole('checkbox').check();
	const bar = main.getByRole('toolbar');
	const more = bar.getByRole('button', { name: 'More', exact: true });
	await more.click();
	const compare = page.getByRole('menuitem', { name: 'Compare with another model' });
	await expect(compare).toHaveAttribute('aria-disabled', 'true');
	await expect(compare).toHaveAttribute(
		'title',
		'The texts of these documents were read by different jobs. Choose documents read by one job.'
	);
	// Reached with the keyboard all the same, it says why in a toast.
	await compare.focus();
	await page.keyboard.press('Enter');
	await expect(page.locator('.toast')).toHaveText(
		'The texts of these documents were read by different jobs. Choose documents read by one job.'
	);
	await expect(page.getByRole('dialog')).toHaveCount(0);

	// The bulletin alone: read by one job.
	if (await compare.isVisible()) await page.keyboard.press('Escape');
	await row('Interview with the imam').getByRole('checkbox').uncheck();
	await more.click();
	await expect(compare).toHaveAttribute('aria-disabled', 'false');
	await compare.click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toContainText('On the document selected.');
	await expect(dialog.getByRole('radio')).toHaveCount(0);
	await dialog.getByRole('button', { name: 'Start' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bulletin, May 1957 (compared)');
	const made = (await asked(page)).find((a) => a.cmd === 'compare_job');
	expect((made?.args.asked as { documents: unknown }).documents).toEqual({
		kind: 'chosen',
		sources: ['00000000-0000-0000-0000-000000000001']
	});
});

test('a document with no text read says so on the action', async ({ page }) => {
	await openView(page, 'project');
	const main = page.getByRole('main');
	await expect(main.getByRole('table')).toBeVisible();
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	await main.getByRole('toolbar').getByRole('button', { name: 'More', exact: true }).click();
	const compare = page.getByRole('menuitem', { name: 'Compare with another model' });
	await expect(compare).toHaveAttribute('title', /^Nothing has been read into text from /);
});

test('a finished job’s menu in the sidebar opens the same comparison', async ({ page }) => {
	await openView(page, 'new', '&letters');
	await page
		.locator('#job-list')
		.getByRole('button', { name: new RegExp(LETTERS) })
		.first()
		.click({ button: 'right' });
	const menu = page.getByRole('menu', { name: `Actions for “${LETTERS}”` });
	// On macOS the menu opens once the button is let go: WebKit closed one opened under a held
	// button, its rounded corner at the pointer.
	await expect(menu, 'the job’s menu opens on a right click').toBeVisible();
	await menu.getByRole('menuitem', { name: 'Compare with another model' }).click();
	await expect(menu).toBeHidden();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toBeVisible();
	await expect(
		dialog.getByRole('radio', { name: 'Only the documents you corrected or reviewed (2)' })
	).toBeChecked();
	await dialog.getByRole('button', { name: 'Start' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(`${LETTERS} (compared)`);
	const made = (await asked(page)).find((a) => a.cmd === 'compare_job');
	expect((made?.args.asked as { job: string }).job).toBe('00000000-0000-0000-0000-0000000000l1');
});

test('the Jobs page’s menu offers the comparison for the job it opened on, from the keyboard too', async ({
	page
}) => {
	await openView(page, 'all-jobs', '&letters');
	const main = page.getByRole('main');
	const row = main.getByRole('row').filter({ hasText: LETTERS });
	// Rows chosen together: the menu still acts on the job it was opened on.
	await row.getByRole('checkbox').check();
	await main
		.getByRole('row')
		.filter({ hasText: 'Bulletin, May 1957' })
		.first()
		.getByRole('checkbox')
		.check();

	await row.getByRole('cell').nth(2).click({ button: 'right' });
	const menu = page.getByRole('menu', { name: `Actions for “${LETTERS}”` });
	await menu.getByRole('menuitem', { name: 'Compare with another model' }).click();
	const dialog = page.getByRole('dialog', { name: 'Compare with another model' });
	await expect(dialog).toContainText('Only the new model is paid for');
	await dialog.getByRole('button', { name: 'Cancel' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(menu).toHaveCount(0);

	// From the keyboard: the ⋯ button, then the item after Rename.
	const more = row.getByRole('button', { name: `Actions for “${LETTERS}”` });
	await more.focus();
	await page.keyboard.press('Enter');
	await expect(menu.getByRole('menuitem', { name: 'Rename' })).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await expect(menu.getByRole('menuitem', { name: 'Compare with another model' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(dialog).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);
	await expect(more).toBeFocused();
});
