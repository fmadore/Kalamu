// Why a page failed when no provider said it (#451's follow-up), against the sample data
// (`?mock&failed=cut`): a page that could not be cut from its file is worded in French on the
// job's page, the library's own words after the sentence, the English sentence stored unshown.

import { expect, test } from '@playwright/test';

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('a page not cut from its file says why in French', async ({ page }) => {
		await page.goto('/?mock&view=jobs&failed=cut');
		await page.waitForLoadState('networkidle');
		const main = page.getByRole('main');
		await expect(
			main.getByText('Le PDF n’a pas pu être ouvert. (invalid cross-reference table)')
		).toBeVisible();
		await expect(main).not.toContainText('The PDF could not be opened');
	});
});
