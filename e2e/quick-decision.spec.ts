// A quick decision (#494) in New job and on its job's page, against the sample data (`?mock`: one
// saved question set, *Sorting pages*; `?decision` lists a finished quick decision job). New job
// asks a saved set in place of a prompt, offers Gemini Decision 2 and d1-2B, and keeps the level of
// detail under More options, the estimate following it; Start asks consent to send the files to
// Google as for other tasks. The job's page shows the engine's table of answers, sorted by a click
// or a key on a header, a row opened on each page's answers, a page Google refused said so.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';
import type { NewJob } from '../src/lib/bindings/NewJob.js';

test.describe.configure({ timeout: 60_000 });

async function newJob(page: Page, extra = ''): Promise<void> {
	await openView(page, 'new', extra);
	await page.getByRole('button', { name: /^Quick decision/ }).click();
	await expect(page.getByRole('heading', { name: 'Question set' })).toBeVisible();
	// The sample's documents, PDFs a quick decision reads page by page.
	await page.getByRole('main').getByRole('button', { name: 'Add files' }).click();
	await expect(page.getByRole('radio', { name: /Sorting pages/ })).toBeChecked();
}

/** The last estimate's total, as the start panel writes it. */
async function lastEstimate(page: Page): Promise<string | undefined> {
	return page.evaluate(() => {
		const asked = window.__kalamuEstimates ?? [];
		return JSON.stringify(asked[asked.length - 1]?.setups[0]?.options ?? null);
	});
}

test('a quick decision asks a saved set in place of a prompt and offers both models', async ({
	page
}) => {
	await newJob(page);
	// Last among the tasks.
	const tasks = page.locator('.tasks .task');
	await expect(tasks.last()).toContainText('Quick decision');
	await expect(
		page.getByRole('heading', { name: 'Which prompt should the model follow?' })
	).toHaveCount(0);
	const set = page.getByRole('radio', { name: /Sorting pages/ });
	await expect(set).toBeVisible();
	await expect(page.getByText('2 questions')).toBeVisible();
	// The only saved set is the one asked.
	await expect(set).toBeChecked();
	await expect(page.getByRole('button', { name: 'Make or change question sets' })).toBeVisible();
	// Two models read pictures and PDF pages: Google's, chosen first, and d1-2B on this computer,
	// marked until it is downloaded. Neither is named alone.
	await expect(page.getByText(/^Answered by /)).toHaveCount(0);
	const main = page.getByRole('main');
	const model = main.getByRole('combobox', { name: 'Model' });
	await expect(model).toHaveText(/Gemini Decision 2/);
	await main
		.getByRole('combobox', { name: 'Provider' })
		.selectOption({ label: 'Language models (on this computer)' });
	await expect(model).toHaveText(/d1-2B \(preview\) \(not downloaded\)/);
});

test('the level of detail waits under More options and the estimate follows it', async ({
	page
}) => {
	await newJob(page);
	const detail = page.getByLabel('Level of detail');
	await expect(detail).toBeHidden();
	await page.getByText('More options').click();
	await expect(detail).toBeVisible();
	await expect(detail.locator('option:checked')).toHaveText('Medium (usual)');
	await expect(
		page.getByText('A higher level reads finer detail and costs more.', { exact: false })
	).toBeVisible();
	await expect(page.getByText('$0.007', { exact: true }).first()).toBeVisible();
	await detail.selectOption({ label: 'High' });
	await expect.poll(() => lastEstimate(page)).toContain('"resolution":"high"');
	await expect(page.getByText('$0.013', { exact: true }).first()).toBeVisible();
});

test('Start asks consent to send the files to Google and sends the set and its name', async ({
	page
}) => {
	await newJob(page, '&ask-consent');
	const said: string[] = [];
	page.on('dialog', (d) => {
		said.push(d.message());
		void d.accept();
	});
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect.poll(() => page.evaluate(() => window.__kalamuJobAsked !== undefined)).toBe(true);
	const job = (await page.evaluate(() => window.__kalamuJobAsked)) as NewJob;
	expect(job.task).toBe('quick_decision');
	expect(job.setups[0].provider).toBe('gemini');
	expect(job.setups[0].model).toBe('gemini-decision-2');
	expect(job.setups[0].question_set).toBe('Sorting pages');
	expect(job.setups[0].preset_id).toBeNull();
	expect(job.setups[0].options.questions?.questions.map((q) => q.key)).toEqual([
		'handwritten',
		'kind'
	]);
	expect(job.output.formats).toEqual(['csv', 'xlsx', 'json']);
	expect(said.some((s) => s.includes('Google'))).toBe(true);
});

test('with no saved set, one sentence says what one is and where to make it', async ({ page }) => {
	await openView(page, 'prompts');
	await page.getByRole('tab', { name: 'Question sets' }).click();
	page.on('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: 'Delete' }).click();
	await expect(page.getByText('No question set yet.')).toBeVisible();
	await page
		.getByRole('link', { name: 'New job' })
		.or(page.getByRole('button', { name: 'New job' }))
		.first()
		.click();
	await page.getByRole('button', { name: /^Quick decision/ }).click();
	await expect(page.getByText(/A question set is a short list of closed questions/)).toBeVisible();
	await expect(page.getByRole('button', { name: /^Start(?! over)/ })).toBeDisabled();
	await page.getByRole('button', { name: 'Make a question set' }).click();
	await expect(page.getByRole('tab', { name: 'Question sets' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
});

async function decisionJob(page: Page): Promise<void> {
	await openView(page, 'jobs-decision');
	await expect(page.getByRole('heading', { name: 'Answers', exact: true })).toBeVisible();
}

const files = (page: Page) =>
	page.locator('.decisions > .frame > table > tbody > tr:not(.pieces) > th button.file');

test('the answers are a table, with what the numbers mean said above it', async ({ page }) => {
	await decisionJob(page);
	await expect(page.getByText('not a certainty', { exact: false })).toBeVisible();
	await expect(
		page.getByText('not a probability for the whole file', { exact: false })
	).toBeVisible();
	await expect(files(page)).toHaveText(['register-1932.pdf', 'letter-04.jpg', 'circular-12.jpg']);
	const register = page.getByRole('row', { name: /register-1932\.pdf/ }).first();
	// A file of several pages: its yes names the page most likely to say yes.
	await expect(register).toContainText('Yes');
	await expect(register).toContainText('0.88');
	await expect(register).toContainText('(page 2)');
	await expect(register).toContainText('report');
	await expect(register).toContainText('mean level');
	// Its refused page is said in its row, not left as an empty answer.
	await expect(register).toContainText('1 page refused by the provider');
	// No text to review.
	await expect(page.getByRole('button', { name: 'Review' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Compare with another model' })).toHaveCount(0);
});

test('a click or a key on a header sorts the rows, aria-sort saying how', async ({ page }) => {
	await decisionJob(page);
	const header = page.getByRole('columnheader', { name: 'Is this page handwritten?' });
	await expect(header).toHaveAttribute('aria-sort', 'none');
	await header.getByRole('button').click();
	await expect(header).toHaveAttribute('aria-sort', 'ascending');
	await expect(files(page)).toHaveText(['circular-12.jpg', 'register-1932.pdf', 'letter-04.jpg']);
	// Again, by the keyboard: the other way.
	await header.getByRole('button').focus();
	await page.keyboard.press('Enter');
	await expect(header).toHaveAttribute('aria-sort', 'descending');
	await expect(files(page)).toHaveText(['letter-04.jpg', 'register-1932.pdf', 'circular-12.jpg']);
	// By the file's name.
	const byFile = page.getByRole('columnheader', { name: 'File' });
	await byFile.getByRole('button').focus();
	await page.keyboard.press('Space');
	await expect(byFile).toHaveAttribute('aria-sort', 'ascending');
	await expect(header).toHaveAttribute('aria-sort', 'none');
	await expect(files(page)).toHaveText(['circular-12.jpg', 'letter-04.jpg', 'register-1932.pdf']);
});

test('a row opens on each page, its probabilities and the page Google refused', async ({
	page
}) => {
	await decisionJob(page);
	const open = page.getByRole('button', { name: 'Show each page of register-1932.pdf' });
	await expect(open).toHaveAttribute('aria-expanded', 'false');
	await open.click();
	const pages = page.getByRole('table', { name: 'Each page of register-1932.pdf' });
	await expect(pages).toBeVisible();
	await expect(pages.getByRole('row')).toHaveCount(4);
	// Every option's and level's probability.
	await expect(pages).toContainText('letter 0.10 · report 0.80 · printed form 0.10');
	await expect(pages).toContainText('Illegible 0.05 · Hard to read 0.25 · Easy to read 0.70');
	await expect(pages.getByRole('row', { name: /page 3/ })).toContainText('Refused by the provider');
	await page.getByRole('button', { name: 'Hide the pages of register-1932.pdf' }).click();
	await expect(pages).toHaveCount(0);
});

test('the answers are exported again in a format of the task', async ({ page }) => {
	await decisionJob(page);
	const format = page.getByLabel('Format');
	await expect(format.locator('option')).toHaveText([
		'Table for other tools: R, Python… (.csv)',
		'Spreadsheet for Excel (.xlsx)',
		'JSON'
	]);
	await format.selectOption({ label: 'Spreadsheet for Excel (.xlsx)' });
	await page.getByRole('button', { name: 'Export…' }).click();
	await expect(page.getByText('1 file written.')).toBeVisible();
	const exported = await page.evaluate(() => window.__kalamuJobExported);
	expect(exported?.format).toBe('xlsx');
	expect(exported?.replace).toBe(false);

	// Again into the same folder: asked before the file there is replaced, and left when not.
	const asked: string[] = [];
	page.once('dialog', (d) => {
		asked.push(d.message());
		void d.dismiss();
	});
	await page.getByRole('button', { name: 'Export…' }).click();
	await expect.poll(() => asked).toHaveLength(1);
	expect(asked[0]).toBe('“Sorting the 1932 box.xlsx” is already in this folder. Replace it?');
	await expect(page.getByText('1 file written.')).toHaveCount(0);
	page.once('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: 'Export…' }).click();
	await expect(page.getByText('1 file written.')).toBeVisible();
	const again = await page.evaluate(() => window.__kalamuJobExported);
	expect(again?.replace).toBe(true);
});
