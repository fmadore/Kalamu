// Settings › Offline models while a download starts (#388), against the sample data with nothing
// downloading (`?mock&idle`): the row clicked says at once that its download is starting and
// cannot be clicked again, and the other rows wait, saying why, until it ends.

import { expect, test } from '@playwright/test';
import { openMock } from './helpers.js';

test('a download starting is shown at once, and no second one can be started', async ({ page }) => {
	await openMock(page, 'idle&view=settings');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();
	const row = (name: string) =>
		main.locator('.model').filter({ has: page.getByText(name, { exact: true }) });
	const base = row('Whisper Base');
	const e2b = row('Gemma 4 E2B');
	await expect(base).toContainText('Not downloaded');
	await expect(e2b.getByRole('button', { name: 'Download', exact: true })).toBeEnabled();

	await base.getByRole('button', { name: 'Download', exact: true }).click();
	await expect(base).toContainText('Starting the download…');
	await expect(base).not.toContainText('Not downloaded');
	await expect(base.getByRole('button', { name: 'Download', exact: true })).toBeDisabled();
	await expect(e2b.getByRole('button', { name: 'Download', exact: true })).toBeDisabled();
	await expect(e2b).toContainText(
		'One download at a time: the next can start once this one is done.'
	);

	// The sample shell's download fails: the sentence, and only the technical part after it.
	await expect(page.getByText(/^The model could not be downloaded\..*\(HTTP 503\)$/)).toBeVisible();
	await expect(base).toContainText('Not downloaded');
	await expect(e2b.getByRole('button', { name: 'Download', exact: true })).toBeEnabled();
});

test('each offline model says first what it is good for', async ({ page }) => {
	await openMock(page, 'idle&view=settings');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();
	const soma = main
		.locator('.model')
		.filter({ has: page.getByText('Soma-1X Lite 2B', { exact: true }) });
	await expect(soma.locator('.about > p').first()).toHaveText(
		/^Good for: print, handwriting and archives in African languages/
	);
});
