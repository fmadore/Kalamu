// A long recording's note and New job's diagram count its pieces with the models chosen, as the
// engine will cut it, against the sample data (`?mock`): recordings of 42 minutes and two hours
// and a half, sent 20 minutes at a time, or 12 to Gemini Transcribe 1, with speakers or without
// (#687).

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('a long recording’s pieces are counted with the model chosen, speakers or not', async ({
	page
}) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
	await main
		.getByRole('combobox', { name: 'Provider' })
		.first()
		.selectOption({ label: 'Google Gemini' });
	const choose = async (model: RegExp) => {
		await main.getByRole('combobox', { name: 'Model' }).click();
		await page.getByRole('option', { name: model }).click();
	};
	const cut = async (long: number, short: string) => {
		await expect(main).toContainText(
			`Long recording (2 h 30 min): it will be sent in ${long} pieces, cut at pauses.`
		);
		await expect(main).toContainText(`Cut at pauses into ${short}`);
	};

	await choose(/^Gemini Helium/);
	const speakers = main.getByRole('checkbox', { name: 'Label speakers' });
	await speakers.uncheck();
	await cut(8, '2 pieces of about 20 min');

	await choose(/^Gemini Transcribe 1/);
	await expect(speakers).not.toBeChecked();
	await cut(13, '4 pieces of about 12 min');

	await choose(/^Gemini Helium/);
	await cut(8, '2 pieces of about 20 min');
	await speakers.check();
	await choose(/^Gemini Transcribe 1/);
	await expect(speakers).toBeChecked();
	await cut(13, '4 pieces of about 12 min');
});
