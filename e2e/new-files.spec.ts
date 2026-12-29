// What is new in a project's folders (issue #589): the project's page says how many files came
// into the folders its documents came from; Add what is new… lists them, each ticked, adds what
// is ticked and leaves out the rest, which is not said again; New job can open on them set up as
// the project's last job was; and the researcher says which folders are looked in.

import { expect, test, type Page } from '@playwright/test';
import { heldBack, openView } from './helpers.js';

const ADD = 'Add what is new…';
const open = (page: Page, extra = '') => openView(page, 'project', `&originals-found${extra}`);

/** Opens the dialog from the notice, and gives it. */
async function dialogOf(page: Page) {
	await page.getByRole('main').getByRole('button', { name: ADD }).click();
	return page.getByRole('dialog', { name: 'What is new in this project’s folders' });
}

const documents = (page: Page) => page.getByRole('main').getByRole('table');

test('the page says what came, and adds what is ticked', async ({ page }) => {
	const main = await open(page, '&new-files');
	await expect(main).toContainText('4 new files in “Letters 1956” and 1 in “Bulletin”.');
	// Nothing is added until it is asked.
	await expect(documents(page)).not.toContainText('IMG_4012');
	const dialog = await dialogOf(page);
	await expect(dialog.getByRole('heading', { level: 3 })).toHaveText([
		'Letters 1956',
		'Bulletin',
		'Interviews 2024',
		'Folders not looked in'
	]);
	await expect(dialog.getByRole('row').filter({ hasText: 'IMG_4012.jpg' })).toContainText(
		'Second visit'
	);
	await expect(dialog).toContainText('Kalamu cannot look in this folder: it is not there');
	await dialog.getByRole('checkbox', { name: 'Add “receipt.pdf”' }).uncheck();
	await expect(dialog).toContainText(
		'The file you unticked stays where it is, and is no longer said to be new.'
	);
	const all = dialog.getByRole('checkbox', { name: 'Add every new file in “Letters 1956”' });
	expect(await all.evaluate((box: HTMLInputElement) => box.indeterminate)).toBe(true);
	await dialog.getByRole('button', { name: 'Add 4 files' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.locator('.toast')).toHaveText('4 documents added');
	await expect(documents(page)).toContainText('IMG_4012');
	await expect(documents(page)).toContainText('bulletin-1957-07');
	await expect(documents(page)).not.toContainText('receipt');
	expect(await page.evaluate(() => window.__kalamuLeftOut)).toEqual([
		'C:\\Archives\\Letters 1956\\receipt.pdf'
	]);
	// Neither what was added nor what was left out is said again.
	await expect(main.getByRole('button', { name: ADD })).toHaveCount(0);
});

test('what was left out is listed on asking, and can be added after all', async ({ page }) => {
	await open(page, '&new-files');
	const dialog = await dialogOf(page);
	await expect(dialog).not.toContainText('blurred.jpg');
	await dialog.getByRole('button', { name: 'Show the files left out' }).click();
	const blurred = dialog.getByRole('checkbox', { name: 'Add “blurred.jpg”' });
	await expect(blurred).not.toBeChecked();
	// Everything unticked: there is nothing left to add, only to leave out.
	await dialog.getByRole('checkbox', { name: 'Add every new file in “Letters 1956”' }).uncheck();
	await dialog.getByRole('checkbox', { name: 'Add every new file in “Bulletin”' }).uncheck();
	await expect(dialog.getByRole('button', { name: 'Leave 5 files out' })).toBeVisible();
	await blurred.check();
	await dialog.getByRole('button', { name: 'Add 1 file' }).click();
	await expect(documents(page)).toContainText('blurred');
	await expect(documents(page)).not.toContainText('IMG_4012');
});

test('New job opens on them, set up as the project’s last job was', async ({ page }) => {
	await open(page, '&new-files');
	const dialog = await dialogOf(page);
	await expect(dialog.getByRole('radio', { name: 'Stay on this page' })).toBeChecked();
	await dialog
		.getByRole('radio', { name: 'Open New job with them, set up as “Bulletin, May 1957” was' })
		.check();
	await dialog.getByRole('button', { name: 'Add 5 files' }).click();
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'New job' })).toBeVisible();
	await expect(page.locator('.toast')).toHaveText(
		'Set up as “Bulletin, May 1957” was. Check it, then click Start.'
	);
	await expect(main).toContainText('IMG_4012.jpg');
	await expect(main).toContainText('bulletin-1957-07.pdf');
	await expect(main).toContainText('Will send to Google Gemini and Anthropic Claude');
	await expect(main).toContainText('.txt, .docx');
	await main.getByRole('button', { name: /^Start\b(?! over)/ }).click();
	const asked = await page.waitForFunction(() => window.__kalamuJobAsked);
	const job = await asked.jsonValue();
	expect(job?.setups.map((s) => s.model)).toEqual(['gemini-3.8-flash', 'claude-opus-5-5']);
	expect(job?.settings.languages).toEqual({ mode: 'explicit', languages: ['fr'] });
	expect(job?.sources).toHaveLength(5);
});

test('the researcher says where Kalamu looks', async ({ page }) => {
	const main = await open(page, '&new-files');
	const dialog = await dialogOf(page);
	await expect(dialog).toContainText('Most of the files in it are not this project’s.');
	await dialog.getByRole('button', { name: 'Stop looking in “Letters 1956”' }).click();
	await expect(dialog).toContainText('You asked Kalamu not to look here.');
	await dialog.getByRole('button', { name: 'Look in “Downloads”' }).click();
	await expect(dialog.getByRole('button', { name: 'Stop looking in “Downloads”' })).toBeVisible();
	await dialog.getByRole('button', { name: 'Look in another folder…' }).click();
	await expect(dialog.getByRole('checkbox', { name: 'Add “IMG_0001.jpg”' })).toBeChecked();
	const asked = await page.evaluate(() => window.__kalamuFolders?.map((f) => f.ask));
	expect(asked).toEqual(['stop', 'look', 'through']);
	// Closed without adding: the page says what is new in the folders looked in now.
	await dialog.getByRole('button', { name: 'Close' }).click();
	await expect(main).toContainText('1 new file in “Bulletin” and 1 in');
});

test('a long look says how far it is, and stops', async ({ page }) => {
	await open(page, '&new-files&slow-look');
	const dialog = await dialogOf(page);
	await expect(dialog.getByRole('status')).toContainText('Looking… 1204 files looked at');
	await dialog.getByRole('button', { name: 'Stop', exact: true }).click();
	await expect(dialog).toContainText('You stopped the look: here is what it found until then.');
	await expect(dialog.getByRole('button', { name: 'Add 4 files' })).toBeVisible();
});

test('hundreds of files are drawn a page at a time, and added together', async ({ page }) => {
	await open(page, '&new-files=many');
	const dialog = await dialogOf(page);
	await expect(dialog.getByRole('row')).toHaveCount(200 + 1 + 1 + 1);
	await dialog.getByRole('button', { name: 'Show 200 more' }).click();
	await expect(dialog.getByRole('row')).toHaveCount(400 + 1 + 1 + 1);
	await expect(dialog.getByRole('button', { name: 'Add 455 files' })).toBeVisible();
});

test('a project nothing came into says nothing, and can be told where to look', async ({
	page
}) => {
	const main = await open(page);
	await expect(main.getByRole('button', { name: ADD })).toHaveCount(0);
	await main.getByRole('button', { name: 'Add', exact: true }).click();
	await page.getByRole('menuitem', { name: ADD }).click();
	const dialog = page.getByRole('dialog', { name: 'What is new in this project’s folders' });
	await expect(dialog.getByText('Nothing new', { exact: true })).toHaveCount(2);
	await expect(dialog.getByRole('radio')).toHaveCount(0);
});

test('the page never waits for its folders', async ({ page }) => {
	await page.goto('/?mock');
	await page.waitForLoadState('networkidle');
	const release = await heldBack(page, 'count_new_files', 'waits');
	await page.getByRole('button', { name: /^Missions in French West Africa/ }).click();
	await expect(documents(page)).toContainText('lettre-gouverneur-1956');
	await release();
});
