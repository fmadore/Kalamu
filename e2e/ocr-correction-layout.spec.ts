// Corrected OCR keeping ALTO / PAGE XML / searchable PDF (#262):
// - New job › Correct existing text offers the layout-preserving preset and, when a PDF is
//   added with a vision model, the "Send each page’s image alongside its text" option with
//   explicit disclosure above Start.
// - Workflows offers the "Read and correct, keeping positions" example (Tesseract -> vision
//   correction keeping layout).
// - New job and a job's page name the models those files are not written for, the page with that
//   workflow beside it (#607).

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test.describe('OCR correction keeping layout (#262)', () => {
	test('offers layout preset and page-image option with disclosure in New job', async ({
		page
	}) => {
		await openView(page, 'new');
		const main = page.getByRole('main');

		// Switch to Correct existing text.
		await main.getByRole('button', { name: /^Correct existing text/ }).click();

		// The line-for-line layout-preserving preset is listed in the prompt picker.
		await expect(
			main.getByRole('radio', { name: /OCR correction keeping the layout/ })
		).toBeVisible();

		// Add a PDF file via the mock file picker.
		await main.getByRole('button', { name: 'Add files' }).click();

		// With a PDF source and vision model selected, the page-image option appears.
		const withPage = main.getByRole('checkbox', {
			name: /Send each page’s image alongside its text/
		});
		await expect(withPage).toBeVisible();
		await expect(withPage).not.toBeChecked();

		// Ticking it discloses above Start that page images will be sent alongside the text.
		await withPage.check();
		await expect(
			main.getByText(/Each page’s image will be sent alongside its text to the model/)
		).toBeVisible();
	});

	test('Workflows lists Read and correct, keeping positions example', async ({ page }) => {
		await openView(page, 'workflows');
		await expect(
			page.getByRole('main').getByText('Read and correct, keeping positions', { exact: false })
		).toBeVisible();
	});

	test('New job says which model writes no ALTO, once it is asked for', async ({ page }) => {
		const main = await openView(page, 'new');
		await main.getByRole('button', { name: 'Add files' }).click();
		await main.getByText('Compare models', { exact: true }).click();
		await main.getByRole('button', { name: 'Compare with another model' }).click();
		await main
			.getByRole('combobox', { name: 'Provider' })
			.nth(1)
			.selectOption({ label: 'Tesseract (on this computer)' });
		const without = main.getByText(
			'No ALTO XML from Gemini Helium: this model does not report where its text sits on the page.'
		);
		const alto = main
			.getByRole('group', { name: /^Formats/ })
			.getByRole('checkbox', { name: /^ALTO XML/ });
		await expect(alto).toBeVisible();
		await expect(without).toHaveCount(0);
		await alto.check();
		await expect(without).toBeVisible();
		await alto.uncheck();
		await expect(without).toHaveCount(0);
	});

	test('a job says which model wrote no ALTO or PAGE XML, and opens the workflow that keeps them', async ({
		page
	}) => {
		const main = await openView(page, 'jobs', '&unplaced');
		const written = main.getByRole('region', { name: /^Written/ });
		await expect(written).toContainText(
			'No ALTO XML or PAGE XML from Claude Opus 5.5: this model does not report where its text sits on the page. To have them, let Tesseract place the words and another model correct them.'
		);
		await written.getByRole('button', { name: 'Read and correct, keeping positions' }).click();
		// The example opens as a new workflow, Tesseract asked the language it is to read.
		await expect(main.getByRole('textbox', { name: 'Name of the workflow' })).toHaveValue(
			'Read and correct, keeping positions'
		);
		await expect(main.getByRole('combobox', { name: 'Language', exact: true })).toBeVisible();
		await expect(main.getByRole('combobox', { name: 'Translate into' })).toHaveCount(0);
		// Once saved, it is ready to run on the job's file.
		await main.getByRole('button', { name: 'Save', exact: true }).click();
		await expect(main.getByRole('region', { name: 'Run this workflow' })).toContainText('1 file');
	});

	test('a job whose models all write every format says nothing of it', async ({ page }) => {
		const main = await openView(page, 'jobs');
		const written = main.getByRole('region', { name: /^Written/ });
		await expect(written.getByRole('listitem').first()).toBeVisible();
		await expect(written).not.toContainText('does not report where');
	});
});
