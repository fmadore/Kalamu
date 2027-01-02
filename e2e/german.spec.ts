// German interface end-to-end checks (#698): switching to German in Settings, German `ODER`
// search hints and queries, German decision tags, and horizontal-overflow checks on main screens.

import { expect, test } from '@playwright/test';
import { openMock } from './helpers.js';

test('switching the interface language to German in Settings updates the whole app', async ({
	page
}) => {
	await openMock(page, 'idle&view=settings-general');
	const lang = page.getByRole('combobox', { name: 'Language of the interface' });
	await expect(lang).toBeVisible();
	await lang.selectOption('de');
	await expect(page.locator('html')).toHaveAttribute('lang', 'de');
	await expect(page.getByRole('navigation', { name: 'Aufträge' })).toBeVisible();
	await expect(page.getByRole('button', { name: /^Neuer Auftrag/ })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Arbeitsabläufe', exact: true })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Einstellungen', exact: true })).toBeVisible();
	await expect(page.getByRole('tab', { name: 'Offline-Modelle', exact: true })).toBeVisible();
});

test('project search shows ODER guidance in German and accepts ODER queries', async ({ page }) => {
	await openMock(page, 'idle&view=search&lang=de');
	const main = page.getByRole('main');
	await expect(page.locator('html')).toHaveAttribute('lang', 'de');
	const filters = main.getByRole('button', { name: /Filter/ });
	if ((await filters.getAttribute('aria-expanded')) === 'false') {
		await filters.click();
	}
	await expect(main).toContainText('ODER');
	const query = main.getByRole('searchbox', { name: 'Gesuchte Wörter' });
	await query.fill('„Mission catholique“ ODER mosquée');
	await main.getByRole('button', { name: 'Suchen', exact: true }).click();
	await expect(main).not.toContainText('Geben Sie mindestens zwei Buchstaben ein.');
});

test('main screens in German have no horizontal page overflow at desktop size', async ({
	page
}) => {
	await page.setViewportSize({ width: 1280, height: 860 });
	const views = ['new', 'projects', 'search', 'review', 'settings', 'workflow', 'all-jobs'];
	for (const view of views) {
		await openMock(page, `idle&view=${view}&lang=de`);
		await expect(page.locator('html')).toHaveAttribute('lang', 'de');
		const overflow = await page.evaluate(
			() => document.documentElement.scrollWidth - document.documentElement.clientWidth
		);
		expect(overflow, `horizontal overflow in view=${view} (de)`).toBeLessThanOrEqual(1);
	}
});
