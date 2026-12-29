// Pages lying on their side (#607), against the sample data's folder (`?sideways`,
// src/lib/dev/mockPhotos.ts): IMG_0202 and IMG_0203 of four photographs lie on their side, and so
// does the second page of a PDF. Each is said on its row until it is turned; the photographs are
// turned together, those that stand left as they are; a PDF is turned elsewhere.

import { expect, test } from '@playwright/test';
import { heldBack, openView } from './helpers.js';

const SAID = /^\s*Looks turned on its side/;

test('photographs lying on their side are said so, and turned together', async ({ page }) => {
	await openView(page, 'new', '&sideways');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add a folder' }).click();
	const row = (name: string) => main.getByRole('listitem').filter({ hasText: name });
	await expect(main.getByText(SAID)).toHaveCount(2);
	for (const name of ['IMG_0202.jpg', 'IMG_0203.jpg'])
		await expect(row(name).getByText('Turn it upright in Turn or crop…')).toBeVisible();

	// From a photograph that stands, only all the others are offered the same.
	await main.getByRole('button', { name: 'Turn or crop… IMG_0201.jpg' }).click();
	const others = page.getByRole('checkbox', { name: 'Do the same for the 3 other photos' });
	const lying = page.getByRole('checkbox', {
		name: 'Do the same for the other photo turned on its side'
	});
	await expect(others).toBeVisible();
	await expect(lying).toHaveCount(0);
	await page.keyboard.press('Escape');

	await main.getByRole('button', { name: 'Turn or crop… IMG_0202.jpg' }).click();
	const dialog = page.getByRole('dialog', { name: 'Turn or crop IMG_0202.jpg' });
	await others.check();
	await lying.check();
	await expect(others).not.toBeChecked();
	await dialog.getByRole('button', { name: 'Turn right' }).click();
	await expect(dialog.getByText(/it is upside down now, which Kalamu does not see/)).toBeVisible();
	await dialog.getByRole('button', { name: 'Keep' }).click();
	await expect(page.getByText('Changes kept for IMG_0202.jpg and 1 other photo')).toBeVisible();
	await expect(main.getByText('1 page turned or cropped')).toHaveCount(2);
	await expect(main.getByText(SAID)).toHaveCount(0);

	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(main.getByText(SAID)).toHaveCount(2);
});

test('a page of a PDF lying on its side is turned in another program', async ({ page }) => {
	await openView(page, 'new', '&sideways');
	const main = page.getByRole('main');
	const answer = await heldBack(page, 'check_sides', 'waits');
	await main.getByRole('button', { name: 'Add files' }).click();
	const looking = main
		.getByRole('status')
		.filter({ hasText: 'Looking for pages turned on their side…' });
	await expect(looking).toBeVisible();
	await answer();
	await expect(looking).toHaveCount(0);
	const said = main.getByText(SAID);
	await expect(said).toContainText('(page 2)');
	await expect(said).toContainText('Kalamu cannot turn the pages of a PDF');

	// A translation reads the PDF's text, not its pages.
	await main.getByRole('button', { name: /^Translate a text/ }).click();
	await expect(said).toHaveCount(0);
});
