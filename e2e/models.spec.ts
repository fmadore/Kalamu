// Which model read a project with the fewest errors (#588), against the sample data (`?mock`):
// the answer in a sentence, each model beside another on the pages both read, why nothing can be
// said of some documents, and the way to a model's last job and back. The figures are the
// engine's, tested there.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('the models are opened from the project, and say which made fewer errors', async ({
	page
}) => {
	const main = await openView(page, 'project');
	await main.getByRole('button', { name: 'Models', exact: true }).click();
	const scans = main.getByRole('region', { name: 'Extract text' });
	await expect(scans).toContainText(
		'On the 24 pages both read, Claude Sonnet 5.6 made fewer errors than Gemini Helium: ' +
			'1.2% of characters and 4.1% of words wrong, against 2.9% and 8.2%.'
	);
	const row = (name: string) => scans.getByRole('row', { name });
	await expect(row('Claude Sonnet 5.6')).toContainText('Ahead');
	await expect(row('Claude Sonnet 5.6')).toContainText('1.2% against 2.9%');
	// A tenth of a cent is not nothing, and an engine on this computer is.
	await expect(row('Newspaper or magazine · Running text').first()).toContainText('$0.0021');
	await expect(row('Tesseract 5')).toContainText('Nothing to pay');
	await expect(row('Thinking: High')).toContainText('Few pages');

	// Beside another: two that share no page say so.
	const beside = scans.getByRole('combobox', { name: 'Compare with' });
	await beside.selectOption('Gemini Helium (Thinking: High)');
	await expect(
		scans.getByRole('columnheader', { name: 'Same pages as Gemini Helium (Thinking: High)' })
	).toBeVisible();
	await expect(row('Tesseract 5')).toContainText('No page in common');
	await expect(row('Newspaper or magazine · Running text').first()).toContainText(
		'1.7% against 0.9%'
	);

	const spoken = main.getByRole('region', { name: 'Transcribe audio' });
	await expect(spoken).toContainText(
		'On the 12 parts both read, Gemini Transcribe 1 and Whisper Large v3 Turbo made as many errors'
	);
	await expect(spoken).toContainText('3 not compared');
});

test('some documents alone, and why nothing can be said of them', async ({ page }) => {
	const main = await openView(page, 'models');
	const scans = main.getByRole('region', { name: 'Extract text' });
	await main.getByRole('combobox', { name: 'Documents' }).selectOption('Letters');
	await expect(scans).toContainText('These models read different pages');
	await expect(scans).toContainText('choose “Compare with another model”');
	await expect(scans.getByRole('columnheader', { name: /^Same pages/ })).toHaveCount(0);

	// A job is opened, and what was asked is found again on the way back.
	await scans
		.getByRole('button', { name: /: open “Bulletin/ })
		.first()
		.click();
	await expect(page.getByRole('heading', { level: 1, name: /Bulletin/ })).toBeVisible();
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('combobox', { name: 'Documents' })).toHaveValue(/c1$/);
	await expect(scans).toContainText('These models read different pages');

	await main.getByRole('combobox', { name: 'Documents' }).selectOption('The whole project');
	const tag = main.getByRole('combobox', { name: 'Tag' });
	await tag.selectOption('Pilgrimage');
	await expect(scans).toContainText('On the 8 pages both read');
	await expect(scans).toContainText('That is too few to go by');
	await tag.selectOption('Interviews');
	await expect(main).toContainText('Only one model read pages you checked');
});

test('the table is exported', async ({ page }) => {
	const main = await openView(page, 'models');
	await main.getByRole('button', { name: 'Export the table…' }).click();
	await expect(page.getByText('Exported.')).toBeVisible();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });
	test('the answer reads as French does', async ({ page }) => {
		const main = await openView(page, 'models');
		await expect(main.getByRole('region', { name: 'Extraire le texte' })).toContainText(
			/Sur les 24 pages que les deux ont lues, Claude Sonnet 5\.6 a fait moins d’erreurs que Gemini Helium\s: 1,2\s% des caractères et 4,1\s% des mots erronés, contre 2,9\s% et 8,2\s%\./
		);
	});
});
