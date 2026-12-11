// A long recording's note and New job's diagram count its pieces with the models chosen, as the
// engine will cut it, against the sample data (`?mock`): recordings of 42 minutes and two hours
// and a half, Gemini Transcribe 1 sent 12 minutes at a time with speakers and an hour without.

import { expect, test } from '@playwright/test';

test('a long recording’s pieces are counted with the model chosen, speakers or not', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
	await main
		.getByRole('combobox', { name: 'Provider' })
		.first()
		.selectOption({ label: 'Google Gemini' });
	await main.getByRole('combobox', { name: 'Model' }).click();
	await page.getByRole('option', { name: /^Gemini Transcribe 1/ }).click();

	// With speakers, Google's 15 minutes: pieces of 12.
	const speakers = main.getByRole('checkbox', { name: 'Label speakers' });
	await expect(speakers).toBeChecked();
	await expect(main).toContainText(
		'Long recording (2 h 30 min): it will be sent in 13 pieces, cut at pauses.'
	);
	await expect(main).toContainText('Cut at pauses into 4 pieces of about 12 min');

	// Without them, an hour at a time: the long one in three, the first whole.
	await speakers.uncheck();
	await expect(main).toContainText(
		'Long recording (2 h 30 min): it will be sent in 3 pieces, cut at pauses.'
	);
	await expect(main).toContainText('Short enough to send whole: one piece');
});
