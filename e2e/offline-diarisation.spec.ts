// Offline speaker diarisation (#310): Whisper and Cohere Transcribe 2 enable Label speakers,
// warn when Speaker labelling has not been downloaded yet (while allowing transcription without
// speakers), and let the researcher download it in Settings › Offline models.

import { expect, test } from '@playwright/test';

test('offline transcription warns when speaker labelling is not downloaded and downloads it in Settings', async ({
	page
}) => {
	await page.goto('/?mock&idle&diarisation=none&view=new');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');

	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	await main
		.getByRole('combobox', { name: 'Provider' })
		.first()
		.selectOption({ label: 'Whisper (on this computer)' });

	const speakers = main.getByRole('checkbox', { name: 'Label speakers' });
	await expect(speakers).toBeEnabled();
	await expect(speakers).toBeChecked();
	await expect(main.getByText(/Speaker labelling has not been downloaded yet/)).toBeVisible();

	// Turning off Label speakers removes the download requirement for transcription alone.
	await speakers.uncheck();
	await expect(main.getByText(/Speaker labelling has not been downloaded yet/)).toBeHidden();

	// Turning it back on and jumping to Settings lets the researcher download Speaker labelling.
	await speakers.check();
	await main.getByRole('button', { name: 'Download in Settings' }).first().click();

	const row = main
		.locator('.model')
		.filter({ has: page.getByText('Speaker labelling', { exact: true }) });
	await expect(row).toContainText('33 MB');
	await expect(row).toContainText('Not downloaded');
	await row.getByRole('button', { name: 'Download', exact: true }).click();
	await expect(row).toContainText('Downloaded');
});
