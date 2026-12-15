// Corrected OCR keeping ALTO / PAGE XML / searchable PDF (#262):
// - New job › Correct existing text offers the layout-preserving preset and, when a PDF is
//   added with a vision model, the "Send each page’s image alongside its text" option with
//   explicit disclosure above Start.
// - Workflows offers the "Read and correct, keeping positions" example (Tesseract -> vision
//   correction keeping layout).

import { expect, test } from '@playwright/test';

test.describe('OCR correction keeping layout (#262)', () => {
	test('offers layout preset and page-image option with disclosure in New job', async ({
		page
	}) => {
		await page.goto('/?mock&view=new');
		await page.waitForLoadState('networkidle');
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
		await page.goto('/?mock&view=workflows');
		await page.waitForLoadState('networkidle');
		await expect(
			page.getByRole('main').getByText('Read and correct, keeping positions', { exact: false })
		).toBeVisible();
	});
});
