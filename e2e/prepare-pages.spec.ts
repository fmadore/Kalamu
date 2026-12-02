// New job's *Turn or crop…* (#53), against the sample folder of photographs: a page turned,
// cropped and split where its two pages meet, kept for the photograph and said on its row; Undo
// puts it back, Escape leaves without keeping, and the whole of it works from the keyboard.

import { expect, test, type Page } from '@playwright/test';

async function openPhotos(page: Page): Promise<void> {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	await page.getByRole('main').getByRole('button', { name: 'Add a folder' }).click();
	await expect(
		page.getByRole('main').getByRole('button', { name: 'Remove IMG_10.jpg' })
	).toBeVisible();
}

test('a photo is turned, cropped and split, kept, and put back with Undo', async ({ page }) => {
	await openPhotos(page);
	const main = page.getByRole('main');
	// Nothing new on the way: one button on the row, and no page is said to be prepared.
	await expect(main.getByText(/turned or cropped/)).toHaveCount(0);
	await main.getByRole('button', { name: 'Turn or crop… IMG_10.jpg' }).click();

	const dialog = page.getByRole('dialog', { name: 'Turn or crop IMG_10.jpg' });
	await expect(dialog).toBeVisible();
	await expect(dialog.getByRole('img', { name: 'IMG_10.jpg, as photographed' })).toBeVisible();
	const keep = dialog.getByRole('button', { name: 'Keep' });
	await expect(keep).toBeDisabled();

	await dialog.getByRole('button', { name: 'Turn right' }).click();
	await dialog.getByRole('checkbox', { name: 'Crop the edges' }).check();
	const box = dialog.getByRole('application', { name: 'Part kept' });
	await expect(box).toBeVisible();
	// The box moves with the arrow keys and shrinks with Shift and the arrow keys.
	await box.focus();
	const before = await box.boundingBox();
	await page.keyboard.press('ArrowLeft');
	await page.keyboard.press('Shift+ArrowLeft');
	const after = await box.boundingBox();
	expect(after && before && after.x < before.x).toBe(true);
	expect(after && before && after.width < before.width).toBe(true);

	await dialog.getByRole('checkbox', { name: 'Two pages side by side' }).check();
	const fold = dialog.getByRole('slider', { name: 'Where the two pages meet' });
	await fold.focus();
	await page.keyboard.press('ArrowLeft');
	await expect(fold).toHaveAttribute('aria-valuetext', /% from the left/);

	await keep.click();
	await expect(dialog).toHaveCount(0);
	await expect(main.getByText('1 page turned or cropped')).toBeVisible();
	await expect(page.getByText('Changes kept for IMG_10.jpg')).toBeVisible();

	// Opened again, the page is as kept: Keep waits for a change, As photographed is offered.
	await main.getByRole('button', { name: 'Turn or crop… IMG_10.jpg' }).click();
	await expect(dialog.getByRole('checkbox', { name: 'Crop the edges' })).toBeChecked();
	await expect(dialog.getByRole('button', { name: 'Keep' })).toBeDisabled();
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);

	await page.getByRole('button', { name: 'Undo' }).click();
	await expect(main.getByText('1 page turned or cropped')).toHaveCount(0);
});

test('As photographed puts a page back, and Escape keeps nothing', async ({ page }) => {
	await openPhotos(page);
	const main = page.getByRole('main');
	const open = main.getByRole('button', { name: 'Turn or crop… IMG_10.jpg' });
	await open.click();
	const dialog = page.getByRole('dialog', { name: 'Turn or crop IMG_10.jpg' });
	await dialog.getByRole('button', { name: 'Turn left' }).click();
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);
	await expect(open).toBeFocused();
	await expect(main.getByText(/turned or cropped/)).toHaveCount(0);

	await open.click();
	const asTaken = dialog.getByRole('button', { name: 'As photographed' });
	await expect(asTaken).toBeDisabled();
	await dialog.getByRole('button', { name: 'Turn left' }).click();
	await expect(asTaken).toBeEnabled();
	await asTaken.click();
	await expect(dialog.getByRole('button', { name: 'Keep' })).toBeDisabled();
	await dialog.getByRole('button', { name: 'Cancel' }).click();
	await expect(dialog).toHaveCount(0);
});
