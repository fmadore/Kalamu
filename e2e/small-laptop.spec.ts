// #585: the screens at 1280 × 800, a small laptop's window, with the sidebar open. In French,
// whose labels are the longest, and in English: each keeps its room for what is read there.

import { expect, test, type Page } from '@playwright/test';
import { openView, primary } from './helpers.js';

/** Opens the sample data on `view` once its fonts are in, which its measures need. */
async function open(page: Page, view: string) {
	const main = await openView(page, view);
	await page.evaluate(() => document.fonts.ready);
	return main;
}

/** How tall the first element `selector` names is drawn. */
const heightOf = (page: Page, selector: string) =>
	page
		.locator(selector)
		.first()
		.evaluate((el) => el.getBoundingClientRect().height);

for (const locale of ['fr-FR', 'en-US']) {
	test.describe(`at 1280 × 800, in ${locale}`, () => {
		test.use({ locale, viewport: { width: 1280, height: 800 } });

		test('All jobs shows ten jobs', async ({ page }) => {
			const main = await open(page, 'all-jobs');
			const whole = main
				.locator('tbody tr')
				.evaluateAll(
					(rows) => rows.filter((r) => r.getBoundingClientRect().bottom <= innerHeight).length
				);
			expect(await whole).toBeGreaterThanOrEqual(10);
		});

		test('a job’s page keeps its name and buttons to two rows', async ({ page }) => {
			await open(page, 'jobs');
			expect(await heightOf(page, '.masthead')).toBeLessThan(100);
		});

		test('the text’s bar in a review keeps one row', async ({ page }) => {
			const main = await open(page, 'review');
			await expect(main.locator('.pane.text .pane-bar .count')).toBeVisible();
			expect(await heightOf(page, '.pane.text .pane-bar')).toBeLessThan(50);
		});

		test('a project’s sections stand above its work, or beside it once there is room', async ({
			page
		}) => {
			const main = await open(page, 'project');
			const sections = main.getByRole('navigation', { name: 'Collections' });
			const table = main.getByRole('table');
			const places = async () => {
				const [nav, work] = [await sections.boundingBox(), await table.boundingBox()];
				return { above: nav!.y + nav!.height <= work!.y, beside: nav!.x + nav!.width <= work!.x };
			};
			expect(await places()).toEqual({ above: true, beside: false });
			// Two rows: the documents and their collections, then the rest.
			expect(await heightOf(page, 'nav.sections')).toBeLessThan(100);
			await page.keyboard.press(`${await primary(page)}+b`);
			await expect.poll(places).toEqual({ above: false, beside: true });
		});

		test('what a screen holds starts where its title does', async ({ page }) => {
			for (const view of ['new', 'all-jobs', 'workflows', 'run', 'workflow', 'document']) {
				await open(page, view);
				const [title, held] = await page.evaluate(() =>
					['.masthead > :first-child', ':is(.sheet, .form) > :first-child'].map((selector) =>
						Math.round(document.querySelector(selector)!.getBoundingClientRect().left)
					)
				);
				expect(held, view).toBe(title);
			}
		});
	});
}

test('a job is deleted from the menu of its own page, once asked', async ({ page }) => {
	const main = await openView(page, 'jobs');
	const title = main.getByRole('heading', { level: 1 });
	const name = (await title.textContent())!.trim();
	/** Chooses Delete in the page's menu, and answers the question it asks. */
	const remove = async (agree: boolean) => {
		const asked = page.waitForEvent('dialog').then(async (dialog) => {
			await (agree ? dialog.accept() : dialog.dismiss());
			return dialog.message();
		});
		await main.getByRole('button', { name: `Actions for “${name}”` }).click();
		await page.getByRole('menuitem', { name: 'Delete', exact: true }).click();
		expect(await asked).toContain(name);
	};
	await remove(false);
	await expect(title).toHaveText(name);
	await remove(true);
	await expect(title).not.toHaveText(name);
});
