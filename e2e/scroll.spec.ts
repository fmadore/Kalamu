// The work area is the window's one scroll (rc2's test pass): a screen opened from the sidebar,
// or gone back to, starts at its top rather than where the screen left was scrolled to, which
// had a click meant for a tab of Settings land on a button lower down. Only back from a review
// finds the list it was opened from where it was left (#388, e2e/search-back.spec.ts). Against
// the sample data (`?mock`), in both engines, in a laptop's window.

import { expect, test, type Page } from '@playwright/test';

test.use({ viewport: { width: 1280, height: 720 } });

const scrolled = (page: Page) => page.getByRole('main').evaluate((el) => el.scrollTop);

test('a screen opened starts at its top, whatever the one left was scrolled to', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	await expect(main.getByRole('heading', { level: 1, name: 'New job' })).toBeVisible();

	// New job scrolled far down, then Settings: at its top, its tabs in view.
	await main.evaluate((el) => (el.scrollTop = el.scrollHeight));
	expect(await scrolled(page)).toBeGreaterThan(300);
	await sidebar.getByRole('button', { name: 'Settings' }).click();
	await expect(main.getByRole('heading', { level: 1, name: 'Settings' })).toBeVisible();
	expect(await scrolled(page)).toBe(0);
	await expect(main.getByRole('tab', { name: 'General' })).toBeInViewport();

	// Settings scrolled, then back to New job: at its top too.
	await main.evaluate((el) => (el.scrollTop = el.scrollHeight));
	expect(await scrolled(page)).toBeGreaterThan(0);
	// Back, as Alt and the left arrow go (src/lib/platform.ts), with the focus off any field.
	await sidebar.getByRole('button', { name: 'Settings' }).focus();
	await page.keyboard.press('Alt+ArrowLeft');
	await expect(main.getByRole('heading', { level: 1, name: 'New job' })).toBeVisible();
	expect(await scrolled(page)).toBe(0);

	// And a screen opened from the sidebar again, the one left scrolled.
	await main.evaluate((el) => (el.scrollTop = el.scrollHeight));
	await sidebar.getByRole('button', { name: 'Prompts' }).click();
	await expect(main.getByRole('heading', { level: 1, name: 'Prompts' })).toBeVisible();
	expect(await scrolled(page)).toBe(0);
});
