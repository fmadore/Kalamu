// What Undo takes back once more was corrected, against the sample data (`?mock`) in both
// engines: a correction's Undo puts the document's corrections back as they stood, so it goes as
// soon as another is made, by its button and by Ctrl+Z (⌘Z on a Mac) alike, and the later one is
// never lost with it. Elements are found by their accessible names, as a screen reader finds them.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView, primary } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

const undo = (page: Page) => page.getByRole('status').getByRole('button', { name: 'Undo' });

/** The button that marks the document reviewed, the document not marked yet. */
async function notReviewed(main: Locator): Promise<Locator> {
	const mark = main.getByRole('button', { name: /^(Mark as reviewed|Reviewed)\s*(Ctrl|⌘)/ });
	if ((await mark.getAttribute('aria-pressed')) === 'true') await mark.click();
	await expect(mark).toHaveAttribute('aria-pressed', 'false');
	return mark;
}

test('a name removed, then the document marked reviewed: Ctrl+Z takes neither back', async ({
	page
}) => {
	const main = await openView(page, 'review-analysis');
	const places = main.getByRole('region', { name: 'Answers' }).locator('[data-field="places"]');
	const dakar = places.locator('[data-item="Dakar"]');
	await expect(dakar).toHaveCount(1);
	const mark = await notReviewed(main);

	await places.getByRole('button', { name: 'Dakar', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Remove from the answers' }).click();
	await expect(dakar).toHaveCount(0);
	await expect(undo(page)).toBeVisible();

	await mark.click();
	await expect(mark).toHaveAttribute('aria-pressed', 'true');
	await expect(undo(page)).toHaveCount(0);
	await page.keyboard.press(`${await primary(page)}+z`);
	// Nothing says that nothing was undone: another change made since shows both still stand.
	await places.getByRole('button', { name: 'Bamako', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Remove from the answers' }).click();
	await expect(places.locator('[data-item="Bamako"]')).toHaveCount(0);
	await expect(dakar).toHaveCount(0);
	await expect(mark).toHaveAttribute('aria-pressed', 'true');

	// The Undo of the last change is there again, and takes back that one alone.
	await page.keyboard.press(`${await primary(page)}+z`);
	await expect(places.locator('[data-item="Bamako"]')).toHaveCount(1);
	await expect(dakar).toHaveCount(0);
	await expect(mark).toHaveAttribute('aria-pressed', 'true');
});

test('a quotation removed, then the interview marked reviewed: the mark is kept', async ({
	page
}) => {
	const main = await openView(page, 'review-interview');
	const pane = main.getByRole('region', { name: 'Answers' });
	const quotes = pane.locator('[data-entry="0"]').first().locator('blockquote');
	await expect(quotes).toHaveCount(2);
	const mark = await notReviewed(main);

	await pane.getByRole('button', { name: /^Remove the quotation “Pendant trois ans/ }).click();
	await expect(quotes).toHaveCount(1);
	await expect(undo(page)).toBeVisible();
	await mark.click();
	await expect(mark).toHaveAttribute('aria-pressed', 'true');
	await expect(undo(page)).toHaveCount(0);
	await page.keyboard.press(`${await primary(page)}+z`);
	await pane.getByRole('button', { name: 'Remove “La tontine comme appui”' }).click();
	await expect(pane.getByRole('heading', { name: 'La tontine comme appui' })).toHaveCount(0);
	await expect(quotes).toHaveCount(1);
	await expect(mark).toHaveAttribute('aria-pressed', 'true');
});

test('a region read again, then typed over: the message keeps no Undo', async ({ page }) => {
	const main = await openView(page, 'review');
	await main.getByRole('button', { name: 'Show text regions' }).click();
	await main.getByRole('button', { name: 'Draw a region' }).click();
	const canvas = main.locator('.desk.scan canvas, .desk.scan img').first();
	const at = await canvas.boundingBox();
	if (!at) throw new Error('no page');
	await page.mouse.move(at.x + at.width * 0.1, at.y + at.height * 0.1);
	await page.mouse.down();
	await page.mouse.move(at.x + at.width * 0.5, at.y + at.height * 0.25, { steps: 6 });
	await page.mouse.up();
	const mine = main.getByRole('button', { name: /^Your region/ });
	await expect(mine).toHaveCount(1);

	const note = page.locator('.region-note');
	await note.getByRole('button', { name: 'Read this region again…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Read this region again' });
	await dialog.getByRole('button', { name: 'Read', exact: true }).click();
	await dialog.getByRole('button', { name: 'Use as this region’s text' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(undo(page)).toBeVisible();

	const field = note.getByRole('textbox', { name: 'What is written here (optional)' });
	await field.fill('Titre de la page');
	await field.press('Tab');
	await expect(mine).toHaveAccessibleName('Your region: Titre de la page');
	await expect(undo(page)).toHaveCount(0);
});
