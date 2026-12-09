// New job keeps the offline model a job was last started with across a restart (#379; 1.13.0-rc3,
// I12): Tesseract started on a page, Kalamu closed and opened again, and Extract text starts from
// Tesseract and the language it read, not the recommended model. Against the sample data
// (`?mock`); a reload is the restart, with what the webview keeps on this computer kept.

import { expect, test, type Page } from '@playwright/test';

async function open(page: Page, extra = ''): Promise<ReturnType<Page['getByRole']>> {
	await page.goto(`/?mock&view=new${extra}`);
	await page.waitForLoadState('networkidle');
	return page.getByRole('main');
}

test('the offline model last started comes back after a restart', async ({ page }) => {
	// `long`: the sample data that starts jobs.
	let main = await open(page, '&long');
	await main.getByRole('button', { name: 'Add files' }).click();
	await expect(main.getByRole('button', { name: /^Remove / })).not.toHaveCount(0);
	let setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	await setups
		.getByRole('combobox', { name: 'Provider' })
		.selectOption({ label: 'Tesseract (on this computer)' });
	await expect(setups.getByRole('combobox', { name: 'Model' }).first()).toHaveText(/Tesseract/);
	await main.getByRole('searchbox', { name: 'Type to find a language' }).fill('French');
	await page.keyboard.press('Enter');

	page.on('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect
		.poll(() => page.evaluate(() => localStorage.getItem('kalamu.newJob.offline')))
		.toContain('tesseract-5');

	// Closed and opened again.
	main = await open(page);
	setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await expect(setups.getByRole('combobox', { name: 'Model' }).first()).toHaveText(/Tesseract/);
	await expect(main.getByRole('region', { name: 'Language' })).toContainText('French');
});
