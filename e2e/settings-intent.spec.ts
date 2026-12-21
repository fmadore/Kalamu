import { expect, test } from '@playwright/test';

test('filter offline models and find an interrupted download outside the filter', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=settings');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();
	const filters = main.getByRole('group', { name: 'Filter offline models' });
	const rows = main.locator('.model');
	const row = (name: string) => rows.filter({ has: page.getByText(name, { exact: true }) });
	await filters.getByRole('button', { name: /^Installed/ }).click();
	await expect(row('Whisper Large v3 Turbo')).toBeVisible();
	const stopped = row('Whisper Small');
	await expect(stopped).toHaveCount(0);
	await main.getByRole('button', { name: 'Show Whisper Small in the list' }).click();
	await expect(stopped).toBeVisible();
	await expect(stopped.getByRole('button').first()).toBeFocused();
	await filters.getByRole('button', { name: /^Interrupted/ }).click();
	await expect(rows).toHaveCount(2);
	const search = main.getByRole('combobox', { name: 'Find a setting' });
	await search.fill('gemma');
	await search.press('Enter');
	await expect(main.locator('#offline-task-analysis')).toBeFocused();
	await filters.getByRole('button', { name: /^Available/ }).click();
	await expect(row('Whisper Base')).toBeVisible();
	await expect(row('Whisper Large v3 Turbo')).toHaveCount(0);
});

// Searching across sections should never require a pointer or submit a setting.
for (const [locale, budget, backup] of [
	['en-US', 'monthly budget', 'backup'],
	['fr-FR', 'plafond mensuel', 'sauvegarde']
] as const) {
	test.describe('settings search in ' + locale, () => {
		test.use({ locale });
		test('a monthly limit and safety copies are reachable by intent', async ({ page }) => {
			await page.goto('/?mock&idle&view=settings-general');
			const main = page.getByRole('main');
			const search = main.getByRole('combobox', {
				name: locale === 'en-US' ? 'Find a setting' : 'Chercher un paramètre'
			});
			await search.fill(budget);
			await search.press('Enter');
			const ceiling = main.getByRole('textbox', {
				name: locale === 'en-US' ? /Stop all work in a month/ : /Arrêter tout travail dans un mois/
			});
			await expect(ceiling).toBeFocused();
			await search.fill(backup);
			await search.press('Enter');
			const copies = main.locator('section[aria-labelledby="database-copies"]');
			await expect(copies).toBeVisible();
			await expect
				.poll(() => copies.evaluate((el) => el.contains(document.activeElement)))
				.toBe(true);
			await search.fill('zzzz12345');
			await search.press('Escape');
			await expect(search).toHaveAttribute('aria-expanded', 'false');
			await search.press('Escape');
			await expect(search).toHaveValue('');
			await expect(copies).toBeVisible();
		});
	});
}
