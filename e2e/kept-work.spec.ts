// Work kept where it was easily lost: a description and a note not saved yet, asked about before
// the screen is left; and Back once a job is deleted, which goes past its pages rather than to an
// empty one.

import { expect, test, type Page } from '@playwright/test';
import { onMac, openMock, openView } from './helpers.js';

const QUESTION = 'Your changes are not saved';

/** Answers the next question asked, and gives what it said. */
function answer(page: Page, accept: boolean): Promise<string> {
	return new Promise((said) =>
		page.once('dialog', (dialog) => {
			said(dialog.message());
			void (accept ? dialog.accept() : dialog.dismiss());
		})
	);
}

test('leaving a document asks about its description and its note', async ({ page }) => {
	const main = await openView(page, 'document');
	const fonds = main.getByRole('textbox', { name: 'Fonds or collection' });
	const before = await fonds.inputValue();
	await fonds.fill('Fonds AOF');
	let asked = answer(page, false);
	await main.locator('button.back').click();
	expect(await asked).toContain(QUESTION);
	await expect(fonds).toHaveValue('Fonds AOF');

	// Put back as it was, nothing is asked for it; a note begun is.
	await fonds.fill(before);
	const notes = main.getByRole('region', { name: 'Analytic memos & fieldnotes' });
	await notes.getByRole('button', { name: 'New memo' }).click();
	await notes.getByRole('textbox').last().fill('Seen on 3 May');
	asked = answer(page, false);
	await main.locator('button.back').click();
	expect(await asked).toContain(QUESTION);
	await expect(notes.getByRole('textbox').last()).toHaveValue('Seen on 3 May');
	asked = answer(page, true);
	await main.locator('button.back').click();
	await asked;
	await expect(fonds).toHaveCount(0);
});

test('Back goes past the pages of a job deleted', async ({ page }) => {
	const main = await openMock(page, 'idle&view=jobs');
	const name = (await main.getByRole('heading', { level: 1 }).textContent())?.trim() ?? '';
	await page.keyboard.press((await onMac(page)) ? 'Meta+n' : 'Control+n');
	await expect(main.getByRole('heading', { level: 1 })).toHaveText('New job');
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('heading', { level: 1 })).toHaveText(name);
	const asked = answer(page, true);
	await main.getByRole('button', { name: 'Delete', exact: true }).first().click();
	expect(await asked).toContain(name);
	await expect(main.getByRole('heading', { level: 1 })).not.toHaveText(name);
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('heading', { level: 1 })).toBeVisible();
	await expect(main.getByRole('heading', { level: 1 })).not.toHaveText(name);
});
