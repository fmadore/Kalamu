// The passages a document shares with the others of its project (#672), against the sample data
// (`?mock&docs=8`: a bulletin and four newspapers): set side by side, what differs marked the same
// way in both; what is said of one kept, noted, taken back and listed; either side opened in its
// review and come back from; and the ways in, from a document's menu and page and from words
// selected in a review. What is shared, and how much, is found by Rust and tested there.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView, selectPhrase } from './helpers.js';

const BULLETIN = 'Bulletin, May 1957';

const passages = (main: Locator) => main.locator('li.passage');

/** The search for reused passages, with no document chosen yet. */
async function opened(page: Page, extra = ''): Promise<Locator> {
	const main = await openView(page, 'search', `&docs=8${extra}`);
	await main.getByRole('button', { name: 'Reused passages', exact: true }).click();
	return main;
}

/** The passages of the document whose title begins with `words`. */
async function looked(page: Page, words = 'bull', extra = ''): Promise<Locator> {
	const main = await opened(page, extra);
	await main.getByRole('searchbox', { name: 'Document whose passages are looked for' }).fill(words);
	await page.keyboard.press('Enter');
	return main;
}

test('a document’s passages are set beside the others’, with what differs marked in both', async ({
	page
}) => {
	const main = await looked(page);
	await expect(main.getByRole('heading', { name: BULLETIN }).first()).toBeVisible();
	await expect(main).toContainText('4 passages shared with 4 other documents');
	await expect(main).toContainText(
		'Each has 25 words or more in common, with 15 other words at most between two parts the same.'
	);
	await expect(main).toContainText('Read the text of 5 of 8 documents');

	const first = passages(main).first();
	await expect(first).toContainText('60 words the same, 1 nearly');
	const mine = first.getByRole('region', { name: BULLETIN });
	const theirs = first.getByRole('region', { name: 'journal-1958-01' });
	// A passage over a page break says both pages; one that ends the document says so.
	await expect(theirs).toContainText('January 1958 · Pages 3–4 · 51% of the document');
	await expect(mine.locator('mark')).toHaveText([
		'prolongé',
		"et sur l'organisation du prochain pèlerinage.",
		'cercles,'
	]);
	await expect(theirs.locator('mark')).toHaveText(['poursuivi', 'cerdes,']);
	await expect(theirs.getByRole('img', { name: 'Words the other document has here' })).toHaveCount(
		1
	);
	// Neither is the original: nothing is struck through nor added.
	await expect(main.locator('del, ins')).toHaveCount(0);
	const ground = (at: Locator) => at.evaluate((el) => getComputedStyle(el).backgroundColor);
	expect(await ground(mine.locator('mark').first())).toBe(
		await ground(theirs.locator('mark').first())
	);
	await expect(passages(main).nth(1)).toContainText('between quotation marks');
	await expect(passages(main).nth(2)).toContainText('The document ends here');
	// The notice said to be boilerplate in one newspaper is, in another.
	await expect(passages(main).nth(3)).toContainText('Boilerplate elsewhere');
});

test('what is said of a passage is kept, noted, taken back, and listed with the rest', async ({
	page
}) => {
	const main = await looked(page);
	const first = passages(main).first();
	const reuse = first.getByRole('button', { name: 'Likely reuse' });
	await expect(first.getByRole('textbox')).toHaveCount(0);
	await reuse.click();
	await expect(reuse).toHaveAttribute('aria-pressed', 'true');
	await expect(first.locator('.chip.hand')).toHaveText('Likely reuse');
	const note = first.getByRole('textbox', { name: 'Your note on this passage' });
	await note.fill('A shorter version, under another title');
	// Left without a key pressed, as by a click elsewhere.
	await main.getByRole('button', { name: 'Choose another document' }).click();
	// The box that takes the focus lists the documents over what is below.
	await expect(main.getByRole('searchbox')).toBeFocused();
	await page.keyboard.press('Escape');

	const list = main.getByRole('region', { name: 'What you said of passages' });
	await expect(list.getByRole('listitem')).toHaveCount(2);
	await expect(list.getByRole('listitem').first()).toContainText(
		'A shorter version, under another title'
	);
	await list.getByRole('button', { name: 'Boilerplate 1' }).click();
	await expect(list.getByRole('listitem')).toHaveCount(1);
	await list.getByRole('button', { name: 'Export the decisions…' }).click();
	await expect(page.getByText('Exported.', { exact: true })).toBeVisible();

	await list.getByRole('button', { name: `${BULLETIN} and journal-1958-03` }).click();
	await expect(passages(main)).toHaveCount(4);
	await expect(note).toHaveValue('A shorter version, under another title');
	// Pressed again, what was said is taken back.
	await reuse.click();
	await expect(reuse).toHaveAttribute('aria-pressed', 'false');
	await expect(first.locator('.chip.hand')).toHaveCount(0);
});

test('what was said of a text read otherwise since asks whether it still holds', async ({
	page
}) => {
	const main = await opened(page, '&reread');
	const said = main
		.getByRole('region', { name: 'What you said of passages' })
		.getByRole('listitem');
	await expect(said).toContainText('Text changed since');
	await said.getByRole('button').click();
	const third = passages(main).nth(2);
	await expect(third).toContainText('One of the two texts has changed since you said so.');
	await third.getByRole('button', { name: 'It still holds' }).click();
	await expect(third).not.toContainText('One of the two texts has changed');
	await expect(third.getByRole('button', { name: 'Boilerplate' })).toHaveAttribute(
		'aria-pressed',
		'true'
	);
});

test('either side opens its review at the passage, and Back finds it again', async ({ page }) => {
	const main = await looked(page);
	const open = passages(main)
		.nth(1)
		.getByRole('button', { name: /^Open in the review: journal-1958-02, Page 1/ });
	await open.click();
	await expect(page.locator('.text.numbered').first()).toBeVisible();
	await page.getByRole('button', { name: 'Back', exact: true }).first().click();
	await expect(passages(main)).toHaveCount(4);
	await expect(open).toBeFocused();
});

test('words selected in a review are looked for in the project’s other documents', async ({
	page
}) => {
	await openView(page, 'review', '&docs=8');
	const text = page.getByRole('main').getByRole('region', { name: 'Reading text' });
	await expect(text).toContainText('deux cents fidèles');
	const find = page.getByRole('button', { name: 'Find elsewhere' });
	await expect(find).toHaveCount(0);
	const phrase =
		"Il a rappelé que les associations doivent déposer leurs statuts auprès de l'admin";
	await selectPhrase(page, phrase);
	await find.click();

	const main = page.getByRole('main');
	await expect(main).toContainText('Looking for this passage alone');
	await expect(main.locator('blockquote')).toHaveText(phrase);
	await expect(main).toContainText('2 passages shared with 2 other documents');
	await expect(passages(main).first()).toContainText('100% of the passage');
	await main.getByRole('button', { name: 'Look for the whole document' }).click();
	await expect(main).toContainText('4 passages shared with 4 other documents');
	await expect(main.locator('blockquote')).toHaveCount(0);

	// Back in the review, the passage's menu leads there too; a few words are too few.
	await main.getByRole('button', { name: 'Back to the review' }).click();
	await expect(text).toContainText('deux cents fidèles');
	await selectPhrase(page, 'deux cents fidèles');
	await page.keyboard.press('Shift+F10');
	await page.getByRole('menuitem', { name: 'Find in the other documents' }).click();
	await expect(main.getByRole('alert')).toHaveText(
		'Kalamu looks for 8 words in common or more, and there are only 3 here. Choose a longer passage, or a lower number under Options if you chose one there.'
	);
});

test('a document’s menu and page look for its passages, once', async ({ page }) => {
	const main = await openView(page, 'project', '&docs=8');
	const row = main.getByRole('row').filter({ hasText: 'journal-1958-01' });
	await row.locator('button[aria-haspopup="menu"]').click();
	await page.getByRole('menuitem', { name: 'Find its reused passages' }).click();
	await expect(main.getByRole('heading', { name: 'journal-1958-01' }).first()).toBeVisible();
	// The same passage, from its other document.
	await expect(passages(main)).toHaveCount(1);
	await expect(passages(main).first().getByRole('region', { name: BULLETIN })).toBeVisible();

	// Another document looked for since is the one come back to.
	await main.getByRole('button', { name: 'Choose another document' }).click();
	await main.getByRole('searchbox').fill('bull');
	await page.keyboard.press('Enter');
	await expect(passages(main)).toHaveCount(4);
	await main.getByRole('heading', { name: BULLETIN }).first().getByRole('button').click();
	await expect(main.getByRole('button', { name: 'Find its reused passages' })).toBeVisible();
	await main.getByRole('button', { name: 'Missions in French West Africa' }).click();
	await expect(passages(main)).toHaveCount(4);
	// Nothing was opened from a review here.
	await expect(main.getByRole('button', { name: 'Back to the review' })).toHaveCount(0);
});

test('fewer or more words, and dates, look again; a date that is none is said', async ({
	page
}) => {
	const main = await looked(page);
	await main.getByText('Options', { exact: true }).click();
	await main.getByRole('combobox', { name: 'Fewest words in common' }).selectOption('50');
	await expect(passages(main)).toHaveCount(1);
	await expect(main).toContainText('Each has 50 words or more in common');
	await main.getByRole('textbox', { name: 'Dated from' }).fill('1957');
	await main.getByRole('textbox', { name: 'to', exact: true }).fill('spring');
	await page.keyboard.press('Enter');
	await expect(main.getByRole('alert')).toContainText('“spring” could not be read as a date.');
	await expect(passages(main)).toHaveCount(0);
	await main.getByRole('textbox', { name: 'to', exact: true }).fill('1960');
	await page.keyboard.press('Enter');
	await expect(passages(main)).toHaveCount(1);
	await expect(main).toContainText('3 documents left out: no date could be read there.');
});

test('how far the project’s text is prepared shows whichever way one looks', async ({ page }) => {
	const main = await opened(page);
	const told = (done: number) =>
		page.evaluate(async (done) => {
			const { __TAURI_INTERNALS__: tauri } = window as unknown as {
				__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
			};
			const project_id = '00000000-0000-0000-0000-0000000000p1';
			const payload = { project_id, done, total: 900 };
			await tauri.invoke('plugin:event|emit', { event: 'search-progress', payload });
		}, done);
	await told(300);
	const bar = main.getByRole('progressbar', { name: 'Search' });
	for (const kind of ['Quotations', 'Words in context', 'Words', 'Reused passages']) {
		await main.getByRole('button', { name: kind, exact: true }).click();
		await expect(bar).toHaveCount(1);
	}
	await told(900);
	await expect(bar).toHaveCount(0);
});

test('a document with no text says so', async ({ page }) => {
	const main = await opened(page);
	await main.getByRole('searchbox').fill('lettre');
	const letters = main.getByRole('button', { name: /^lettre-/ });
	await expect(letters).toHaveCount(2);
	await expect(letters.first()).toContainText('No text read yet');
	await letters.first().click();
	await expect(main.getByRole('alert')).toHaveText(
		'This document has no text read yet. Read it first.'
	);
});
