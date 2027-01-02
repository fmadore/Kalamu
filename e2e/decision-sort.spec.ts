// *Sort and decide* (#494) on a quick decision's job page, against the sample data
// (`?decision`: three files asked three questions; `&decisionProject` makes them documents of
// the project *Box 1932*; `&decisionModels` gives the answers from two exact models). The table
// stays the first way to look; the other sorts the files by one question or several, splits them
// at two thresholds moved by the keyboard, filters the files to check, takes Keep or Set aside by
// hand, and applies the rest after a confirmation, a decision given by hand left unless asked.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

async function sortView(page: Page, extra = ''): Promise<void> {
	await openView(page, 'jobs-decision', extra);
	await expect(page.getByRole('heading', { name: 'Answers', exact: true })).toBeVisible();
	await page.getByRole('radio', { name: /Sort and decide/ }).check();
	await expect(page.getByRole('heading', { name: 'Sort and decide' })).toBeVisible();
}

const counts = (page: Page) => page.locator('.counts');
const cards = (page: Page) =>
	page.getByRole('list', { name: 'Files, highest first' }).locator('> li');

test('the table stays the first way to look, the other named beside it', async ({ page }) => {
	await openView(page, 'jobs-decision');
	await expect(page.getByRole('radio', { name: /Table/ })).toBeChecked();
	await expect(page.getByRole('radio', { name: /Sort and decide/ })).not.toBeChecked();
	await expect(page.getByRole('heading', { name: 'Answers', exact: true })).toBeVisible();
});

test('the files are sorted by the question chosen, their groups counted and said in words', async ({
	page
}) => {
	await sortView(page);
	await expect(counts(page)).toHaveText('Kept: 2 · To check: 0 · Set aside: 1');
	await expect(cards(page).locator('.name')).toHaveText([
		'letter-04.jpg',
		'register-1932.pdf',
		'circular-12.jpg'
	]);
	await expect(cards(page).first()).toContainText('Yes: 0.97');
	await expect(cards(page).last()).toContainText('Set aside');
	// A choice, by an option chosen.
	await page.getByLabel('Sort by').selectOption({ label: 'What kind of document is this page?' });
	await page.getByLabel('Option').selectOption('report');
	await expect(cards(page).first()).toContainText('report: 0.70');
	// The register has a page Google refused: never kept on a choice by the pages it has.
	await expect(counts(page)).toHaveText('Kept: 0 · To check: 1 · Set aside: 2');
	await expect(cards(page).first()).toContainText('Some pages not read');
	// A scale, its thresholds in levels.
	await page.getByLabel('Sort by').selectOption({ label: 'How legible is this page?' });
	await expect(page.getByText('the thresholds are mean levels', { exact: false })).toBeVisible();
	await expect(page.getByRole('slider', { name: 'Keep at or above' })).toHaveAttribute(
		'aria-valuetext',
		'2.4'
	);
});

test('the thresholds move by the keyboard, the counts following, and the band is filtered', async ({
	page
}) => {
	await sortView(page);
	const keep = page.getByRole('slider', { name: 'Keep at or above' });
	await expect(keep).toHaveAttribute('aria-valuetext', '0.70');
	await keep.focus();
	await page.keyboard.press('PageUp');
	await page.keyboard.press('PageUp');
	await expect(keep).toHaveAttribute('aria-valuetext', '0.90');
	await expect(counts(page)).toHaveText('Kept: 1 · To check: 1 · Set aside: 1');
	await page.keyboard.press('ArrowLeft');
	await expect(keep).toHaveAttribute('aria-valuetext', '0.89');
	// The lower threshold never passes the upper one.
	const aside = page.getByRole('spinbutton', { name: 'Set aside below' });
	await aside.fill('0.95');
	await aside.press('Enter');
	await expect(page.getByRole('slider', { name: 'Set aside below' })).toHaveAttribute(
		'aria-valuetext',
		'0.89'
	);
	await aside.fill('0.3');
	await aside.press('Enter');
	await expect(counts(page)).toHaveText('Kept: 1 · To check: 1 · Set aside: 1');
	// The files to check, alone; one opens on its pages.
	await page
		.getByRole('combobox', { name: 'Show', exact: true })
		.selectOption({ label: 'To check only' });
	await expect(cards(page)).toHaveCount(1);
	await expect(cards(page).first()).toContainText('register-1932.pdf');
	await expect(cards(page).first()).toContainText('To check');
	await page.getByRole('button', { name: 'Pages and probabilities of register-1932.pdf' }).click();
	await expect(page.getByRole('table', { name: 'Each page of register-1932.pdf' })).toBeVisible();
});

test('a job outside a project says so and offers nothing to tag', async ({ page }) => {
	await sortView(page);
	await expect(
		page.getByText('Keeping and setting aside need the files in a project', { exact: false })
	).toBeVisible();
	await expect(page.getByRole('button', { name: 'Apply…' })).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'Keep letter-04.jpg' })).toHaveCount(0);
});

test('answers from two exact models are said before applying', async ({ page }) => {
	await sortView(page, '&decisionModels');
	await expect(
		page.getByText('These answers came from more than one exact model', { exact: false })
	).toBeVisible();
	await expect(page.getByText('gemini-decision-2-002', { exact: false })).toBeVisible();
});

test('a decision given by hand is kept by Apply unless asked, after a confirmation', async ({
	page
}) => {
	await sortView(page, '&decisionProject');
	await expect(page.getByText('The decisions go to the documents of Box 1932.')).toBeVisible();
	// By hand: the letter set aside.
	await page.getByRole('button', { name: 'Set aside letter-04.jpg' }).click();
	const letter = cards(page).filter({ hasText: 'letter-04.jpg' });
	await expect(letter.locator('.now')).toHaveText(/Set aside\s+\(by hand\)/);
	await expect(page.getByRole('button', { name: 'Set aside letter-04.jpg' })).toHaveAttribute(
		'aria-pressed',
		'true'
	);

	// Apply, confirmed.
	await page.getByRole('button', { name: 'Apply…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Keep and set aside these documents?' });
	await expect(dialog).toContainText(
		'In Box 1932, 2 documents will be tagged Kept and 1 Set aside.'
	);
	await expect(dialog).toContainText('You can change any of these tags afterwards');
	await expect(dialog).toContainText('Nothing is sent');
	await expect(dialog.getByLabel('Also replace the decisions I gave by hand')).not.toBeChecked();
	await dialog.getByRole('button', { name: 'Apply', exact: true }).click();
	await expect(dialog).toHaveCount(0);
	await expect(
		page.getByText('1 kept and 1 set aside. One decision you gave by hand was left as it was.')
	).toBeVisible();
	await expect(letter.locator('.now')).toHaveText(/Set aside\s+\(by hand\)/);
	await expect(cards(page).filter({ hasText: 'register-1932.pdf' }).locator('.now')).toHaveText(
		'Kept'
	);

	// Again, the hand decision replaced as asked.
	await page.getByRole('button', { name: 'Apply…' }).click();
	await dialog.getByLabel('Also replace the decisions I gave by hand').check();
	await dialog.getByRole('button', { name: 'Apply', exact: true }).click();
	await expect(letter.locator('.now')).toHaveText('Kept');
	const applied = await page.evaluate(() => window.__kalamuDecisionsApplied);
	expect(applied?.overwrite).toBe(true);
	expect(applied?.asked).toEqual({
		criteria: [{ question: 'handwritten', option: 'yes', keep_at: 0.7, set_aside_below: 0.3 }],
		together: 'every'
	});
});

test('several questions sort the files together: when every one keeps a file, or when one does', async ({
	page
}) => {
	await sortView(page, '&decisionProject');
	const more = page.getByRole('button', { name: 'Sort by another question too' });
	await more.click();
	// Each question in a box of its own, the one added ready to be changed.
	const first = page.getByRole('group', { name: 'Question 1' });
	const second = page.getByRole('group', { name: 'Question 2' });
	await expect(second.getByLabel('Sort by')).toBeFocused();
	await expect(second.getByLabel('Sort by')).toHaveValue('kind');
	await expect(second.getByLabel('Option')).toHaveValue('letter');
	await expect(first).toContainText('Kept: 2 · To check: 0 · Set aside: 1');
	await expect(second).toContainText('Kept: 1 · To check: 1 · Set aside: 1');
	// The register is handwritten, but a page of it was refused, and it may be no letter.
	await expect(counts(page)).toHaveText('Kept: 1 · To check: 1 · Set aside: 1');
	await expect(cards(page).locator('.name')).toHaveText([
		'letter-04.jpg',
		'register-1932.pdf',
		'circular-12.jpg'
	]);
	await expect(cards(page).first()).toContainText('1. Yes: 0.97');
	await expect(cards(page).first()).toContainText('2. letter: 0.93');
	await expect(cards(page).nth(1)).toContainText('Some pages not read');

	// One is enough.
	await page
		.getByLabel('Keep a file when')
		.selectOption({ label: 'at least one question keeps it' });
	await expect(counts(page)).toHaveText('Kept: 2 · To check: 0 · Set aside: 1');

	// A question already there is not offered again; the first by its no.
	await expect(second.getByRole('option', { name: 'Is this page handwritten?' })).toBeDisabled();
	await first.getByLabel('Answer').selectOption({ label: 'No' });
	await expect(first).toContainText('Kept: 1 · To check: 0 · Set aside: 2');
	await expect(cards(page).filter({ hasText: 'circular-12.jpg' })).toContainText('1. No: 0.96');

	await page.getByRole('button', { name: 'Apply…' }).click();
	await page.getByRole('button', { name: 'Apply', exact: true }).click();
	await expect
		.poll(() => page.evaluate(() => window.__kalamuDecisionsApplied?.asked))
		.toEqual({
			criteria: [
				{ question: 'handwritten', option: 'no', keep_at: 0.7, set_aside_below: 0.3 },
				{ question: 'kind', option: 'letter', keep_at: 0.7, set_aside_below: 0.3 }
			],
			together: 'any'
		});

	// Every question of the set, and a choice's other options: then there is no more to add.
	await more.click();
	await expect(page.getByRole('group', { name: 'Question 3' })).toContainText('mean levels');
	await more.click();
	await more.click();
	await expect(more).toHaveCount(0);
	await expect(page.getByRole('group', { name: 'Question 5' }).getByLabel('Sort by')).toBeFocused();
	for (const n of [5, 4, 3, 1]) {
		await page.getByRole('button', { name: `Remove question ${n}` }).click();
		await expect(more).toBeFocused();
	}
	// The one left is sorted by alone, at its own thresholds.
	await expect(page.getByLabel('Sort by')).toHaveValue('kind');
	await expect(page.getByRole('group', { name: 'Thresholds' })).toBeVisible();
	await expect(cards(page).first()).toContainText('letter: 0.93');
	await expect(cards(page).first()).not.toContainText('1.');
});

test('a changed threshold cannot apply the previous preview', async ({ page }) => {
	await page.clock.install();
	await sortView(page, '&decisionProject');
	const apply = page.getByRole('button', { name: 'Apply…' });
	await expect(apply).toBeVisible();
	await page.getByRole('button', { name: 'New memo' }).click();
	const draft = page.locator('.sort textarea');
	await draft.fill('Check the register');
	await page.clock.pauseAt(new Date(Date.now() + 60_000));
	await page.getByRole('slider', { name: 'Keep at or above' }).press('PageUp');
	await expect(apply).toHaveCount(0);
	await page.clock.runFor(500);
	await expect(apply).toBeVisible();
	await expect(draft).toHaveValue('Check the register');
});

test('Escape closes the confirmation and applies nothing', async ({ page }) => {
	await sortView(page, '&decisionProject');
	await page.getByRole('button', { name: 'Apply…' }).click();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	expect(await page.evaluate(() => window.__kalamuDecisionsApplied)).toBeUndefined();
});

test('the thresholds are checked on a sample decided without seeing the model’s answers', async ({
	page
}) => {
	await sortView(page, '&decisionProject');
	await page.getByRole('button', { name: 'Check the thresholds on a sample…' }).click();
	await expect(
		page.getByRole('heading', { name: 'Check the thresholds on a sample' })
	).toBeVisible();
	// The register, a page of which was refused, is not in the sample; the others by name.
	const sample = page.getByRole('list', { name: 'Files of the sample' }).locator('> li');
	await expect(sample.locator('.name')).toHaveText(['circular-12.jpg', 'letter-04.jpg']);
	await expect(sample.first()).not.toContainText('Yes:');
	await expect(sample.first()).not.toContainText('Set aside below');
	await expect(page.getByText('0 of 2 decided, drawn from 2.')).toBeVisible();
	await expect(cards(page)).toHaveCount(0);

	await page.getByRole('button', { name: 'Keep letter-04.jpg' }).click();
	await expect(page.getByText('1 of 2 decided', { exact: false })).toBeVisible();
	await expect(page.getByText('No thresholds to suggest yet', { exact: false })).toBeVisible();
	await page.getByRole('button', { name: 'Set aside circular-12.jpg' }).click();
	await expect(page.getByText('2 of 2 decided', { exact: false })).toBeVisible();
	await expect(page.getByText('None of 1 wrong', { exact: false }).first()).toBeVisible();
	await page.getByText('Every threshold', { exact: true }).click();
	await expect(page.getByRole('columnheader', { name: 'At or above, wrong' })).toBeVisible();

	await page.getByRole('button', { name: 'Use these thresholds' }).click();
	const keep = page.getByRole('slider', { name: 'Keep at or above' });
	await expect(keep).not.toHaveAttribute('aria-valuetext', '0.70');
	const at = await keep.getAttribute('aria-valuetext');
	await expect(page.getByRole('slider', { name: 'Set aside below' })).toHaveAttribute(
		'aria-valuetext',
		at ?? ''
	);
	// Applied from here, the record is told of the sample.
	await expect(page.getByRole('button', { name: 'Apply…' })).toBeEnabled();
	await page.getByRole('button', { name: 'Apply…' }).click();
	await page.getByRole('button', { name: 'Apply', exact: true }).click();
	await expect.poll(() => page.evaluate(() => window.__kalamuDecisionsApplied?.sample)).toBe(50);
	await page.getByRole('button', { name: 'Back to every file' }).click();
	await expect(cards(page)).toHaveCount(3);
});

test('several questions suggest thresholds together and support two-person sample agreement', async ({
	page
}) => {
	await sortView(page, '&decisionProject');
	await page.getByRole('button', { name: 'Sort by another question too' }).click();
	await page.getByRole('button', { name: 'Check the thresholds on a sample…' }).click();
	const sample = page.getByRole('list', { name: 'Files of the sample' }).locator('> li');
	await expect(sample.locator('.name')).toHaveText(['circular-12.jpg', 'letter-04.jpg']);
	await expect(page.getByLabel('Accept at most this share wrong')).toBeVisible();
	// What to decide each file for follows how the questions go together.
	await expect(page.getByText('Keep a file only if every question should keep it.')).toBeVisible();
	await page.getByRole('button', { name: 'Keep letter-04.jpg' }).click();
	await expect(page.getByText('1 of 2 decided', { exact: false })).toBeVisible();
	await page.getByRole('button', { name: 'Set aside circular-12.jpg' }).click();
	await expect(page.getByText('None of 1 wrong', { exact: false })).toHaveCount(2);
	await expect(page.getByText('Suggested together', { exact: false })).toBeVisible();
	await expect(page.getByText('Every threshold', { exact: true })).toHaveCount(0);

	// Using suggested thresholds updates every criterion.
	await page.getByRole('button', { name: 'Use these thresholds' }).click();
	const first = page.getByRole('group', { name: 'Question 1' });
	const second = page.getByRole('group', { name: 'Question 2' });
	await expect(first.getByRole('slider', { name: 'Keep at or above' })).not.toHaveAttribute(
		'aria-valuetext',
		'0.70'
	);
	await expect(second.getByRole('slider', { name: 'Keep at or above' })).not.toHaveAttribute(
		'aria-valuetext',
		'0.70'
	);

	// Two-person sample agreement: export blank sheet, compare with a colleague, filter disagreements.
	await page.getByText('Compare with a colleague', { exact: true }).click();
	await page.getByRole('button', { name: 'Export blank sample…' }).click();
	await expect
		.poll(() => page.evaluate(() => window.__kalamuSampleExported))
		.toEqual({
			path: 'C:\\Users\\me\\Documents\\sample-decisions.csv',
			includeDecisions: false,
			sample: 50
		});
	await page.getByRole('button', { name: 'Compare with a colleague’s file…' }).click();
	await expect(
		page.getByText('2 of 2 decided by both: 50% agreement', { exact: false })
	).toBeVisible();
	await expect(
		page.getByRole('list', { name: 'Disagreements' }).getByText('circular-12.jpg')
	).toBeVisible();
	await page.getByLabel('Show disagreements only').check();
	await expect(sample.locator('.name')).toHaveText(['circular-12.jpg']);

	// Applying from here passes both the sample size and the inter-rater agreement to the memo.
	await page.getByRole('button', { name: 'Apply…' }).click();
	await page.getByRole('button', { name: 'Apply', exact: true }).click();
	await expect
		.poll(() => page.evaluate(() => window.__kalamuDecisionsApplied?.agreement?.both))
		.toBe(2);
});
