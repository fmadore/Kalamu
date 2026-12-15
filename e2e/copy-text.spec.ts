// The review's *Copy text*, in the masthead beside the search: the page shown as the researcher
// reads it (their correction, not the model's text), and from its small menu the whole
// document, pages in order and marked as the `.txt` export marks them. Chromium's clipboard is
// read back; WebKit's cannot be read in a test, so there the text the review asked for is read
// from the sample data (`window.__kalamuPlainText`). Absent where the review shows no page text.

import { expect, test, type Page } from '@playwright/test';

async function open(page: Page, view: string): Promise<void> {
	await page.goto(`/?mock&view=${view}`);
	await page.waitForLoadState('networkidle');
}

test.beforeEach(async ({ context, browserName }) => {
	if (browserName === 'chromium')
		await context.grantPermissions(['clipboard-read', 'clipboard-write']);
});

/** What the last copy put on the clipboard, or, in WebKit, what it asked to put there. */
async function copied(page: Page, browserName: string): Promise<string> {
	if (browserName === 'chromium') {
		return (await page.evaluate(() => navigator.clipboard.readText())).replace(/\r\n/g, '\n');
	}
	return page.evaluate(() => window.__kalamuPlainText?.at(-1)?.text ?? '');
}

test('the page shown is copied with its correction, and the whole document from the menu', async ({
	page,
	browserName
}) => {
	await open(page, 'review');
	const main = page.getByRole('main');
	const text = main.getByRole('region', { name: 'Reading text' });
	await expect(text).toContainText('deux cents fidèles');

	// The page corrected first.
	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const editor = main.getByRole('textbox', { name: /^Correct / });
	const read = await editor.inputValue();
	await editor.fill(read.replace('deux cents fidèles', 'quatre cents fidèles'));
	await main.getByRole('button', { name: /^Save correction/ }).click();
	await expect(text).toContainText('quatre cents fidèles');

	// Reached by Tab like the search beside it.
	const copy = main.getByRole('button', { name: 'Copy text', exact: true });
	await main.getByRole('button', { name: 'Search', exact: true }).focus();
	// On macOS, WebKit's Tab stops at fields only unless the system's keyboard navigation is
	// on, and Option+Tab at every control (see add-items.spec.ts).
	const mac = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent));
	await page.keyboard.press(mac ? 'Alt+Tab' : 'Tab');
	await expect(copy).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page.getByText('Text copied.')).toBeVisible();
	await expect.poll(() => copied(page, browserName)).toContain('quatre cents fidèles');
	const pageText = await copied(page, browserName);
	expect(pageText).not.toContain('deux cents fidèles');
	expect(pageText).not.toContain('--- Page');
	expect(pageText.startsWith('Réception au Gouvernement général')).toBe(true);

	// The whole document, from the menu beside it.
	await main.getByRole('button', { name: 'More ways to copy the text' }).click();
	const menu = page.getByRole('menu', { name: 'More ways to copy the text' });
	await expect(menu.getByRole('menuitem')).toHaveText([
		'Copy the text shown',
		'Copy the whole document’s text'
	]);
	await menu.getByRole('menuitem', { name: 'Copy the whole document’s text' }).click();
	await expect(menu).toBeHidden();
	await expect(page.getByText('The whole document’s text is copied.')).toBeVisible();
	await expect.poll(() => copied(page, browserName)).toMatch(/^--- Page 1 ---\n\n/);
	const whole = await copied(page, browserName);
	expect(whole).toContain('quatre cents fidèles');
	expect(whole).toContain('\n\n--- Page 2 ---\n\n');
	expect(whole.indexOf('--- Page 2 ---')).toBeLessThan(whole.indexOf('--- Page 3 ---'));
	expect(whole).toContain('[BLANK PAGE]');
});

test('a transcript copies its turns under the speakers’ names', async ({ page, browserName }) => {
	await open(page, 'review-audio');
	const main = page.getByRole('main');
	await main.getByRole('textbox', { name: 'Name for Speaker 1' }).fill('Awa Traoré');
	await main.getByRole('button', { name: 'Save names' }).click();
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText('Awa Traoré');
	await main.getByRole('button', { name: 'Copy text', exact: true }).click();
	await expect(page.getByText('Text copied.')).toBeVisible();
	await expect.poll(() => copied(page, browserName)).toContain('Awa Traoré: ');
	expect(await copied(page, browserName)).not.toContain('Speaker 1');
});

test('a correction and a video copy their text too', async ({ page, browserName }) => {
	for (const view of ['review-correction', 'review-youtube']) {
		await open(page, view);
		await page.getByRole('main').getByRole('button', { name: 'Copy text', exact: true }).click();
		await expect(page.getByText('Text copied.')).toBeVisible();
		await expect.poll(() => copied(page, browserName)).not.toBe('');
	}
});

test('a review with no page text offers no copy', async ({ page }) => {
	for (const view of ['review-analysis', 'review-contents', 'review-records']) {
		await open(page, view);
		const main = page.getByRole('main');
		await expect(main.getByRole('heading', { level: 1 })).toBeVisible();
		await expect(main.getByRole('button', { name: 'Copy text', exact: true })).toHaveCount(0);
	}
});
