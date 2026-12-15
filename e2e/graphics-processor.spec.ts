// Settings › Offline models on a computer with two graphics cards (`?mock&graphics=two`: an NVIDIA
// card with more memory listed before a Radeon): the researcher chooses which one the offline
// engines use, the checkbox naming the one in use; with one card or none, no choice is offered.

import { expect, test } from '@playwright/test';

test('with two graphics cards, Settings offers a choice and the checkbox follows it', async ({
	page
}) => {
	await page.goto('/?mock&idle&graphics=two&view=settings');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();

	const checkbox = main.getByRole('checkbox', { name: /^Run Whisper, the OCR and the language/ });
	await expect(checkbox).toHaveAccessibleName(/\(NVIDIA GeForce RTX 4070\)$/);
	const device = main.getByRole('combobox', { name: 'Graphics processor to use' });
	await expect(device).toHaveValue('');
	await expect(device.locator('option').first()).toHaveText(
		'Chosen by Kalamu (NVIDIA GeForce RTX 4070)'
	);

	await device.selectOption('AMD Radeon RX 6600');
	await expect(checkbox).toHaveAccessibleName(/\(AMD Radeon RX 6600\)$/);
	await expect(device).toHaveValue('AMD Radeon RX 6600');

	// Back to Kalamu's own choice.
	await device.selectOption('');
	await expect(checkbox).toHaveAccessibleName(/\(NVIDIA GeForce RTX 4070\)$/);

	// Off, the graphics processor is not used: nothing to choose among.
	await checkbox.uncheck();
	await expect(device).toBeDisabled();
});

test('with one graphics card or none, no choice of card is offered', async ({ page }) => {
	await page.goto('/?mock&idle&view=settings');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();
	await expect(
		main.getByRole('heading', { name: 'Text extraction with OCR models' })
	).toBeVisible();
	await expect(main.getByRole('combobox', { name: 'Graphics processor to use' })).toHaveCount(0);
});
