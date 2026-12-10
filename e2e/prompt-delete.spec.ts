// Prompts › Delete and Reset to default ask before a prompt of the researcher's own is removed
// (#388), against the sample data (`?mock&research`: two prompts of the researcher's own). Outside
// the app the question is the browser's own confirm, which Playwright answers.

import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

async function open(page: Page): Promise<void> {
	await page.goto('/?mock&research&view=prompts');
	await page.waitForLoadState('networkidle');
}

test('Delete asks first, and No keeps the prompt', async ({ page }) => {
	await open(page);
	const prompt = page.getByRole('button', { name: /Market traders/ });
	await prompt.click();

	const asked: string[] = [];
	page.once('dialog', (d) => {
		asked.push(d.message());
		void d.dismiss();
	});
	await page.getByRole('button', { name: 'Delete', exact: true }).click();
	await expect
		.poll(() => asked)
		.toEqual([
			'Delete the prompt “Market traders”? This cannot be undone; jobs already run keep the prompt they used.'
		]);
	await expect(prompt).toBeVisible();

	page.once('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: 'Delete', exact: true }).click();
	await expect(prompt).toHaveCount(0);
});

test('Reset to default asks first', async ({ page }) => {
	await open(page);
	await page.getByRole('button', { name: 'Newspaper or magazine Edited' }).click();

	const asked: string[] = [];
	page.once('dialog', (d) => {
		asked.push(d.message());
		void d.dismiss();
	});
	await page.getByRole('button', { name: 'Reset to default' }).click();
	await expect
		.poll(() => asked)
		.toEqual([
			'Reset “Newspaper or magazine” to the default? Your version of it is deleted; jobs already run keep the prompt they used.'
		]);
});
