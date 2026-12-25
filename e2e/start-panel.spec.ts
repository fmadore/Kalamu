// New job's cost and Start, at the foot of a narrow window (#388, A14 of the Mac test day): at
// 640 × 560 the footer took about a third of the window. In a short narrow window it is compact,
// the cost, the ceiling and Start still in view, and what stops Start still said beside it; a
// tall window keeps the footer as it was. And a pipeline saved under a name in use, which asks
// before replacing the other. Against the sample data (`?mock`), in both engines.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

/** The footer's share of the window's height. */
async function share(page: Page): Promise<number> {
	const box = await page.getByRole('complementary', { name: 'Estimated cost' }).boundingBox();
	return (box?.height ?? 0) / (page.viewportSize()?.height ?? 1);
}

async function withFiles(page: Page, task?: RegExp): Promise<void> {
	await openView(page, 'new');
	const main = page.getByRole('main');
	if (task) await main.getByRole('button', { name: task }).click();
	await main.getByRole('button', { name: 'Add files' }).click();
}

test.describe('at 640 × 560', () => {
	test.use({ viewport: { width: 640, height: 560 } });

	test('the footer is compact, with the cost, the ceiling and Start in view', async ({ page }) => {
		await withFiles(page);
		const footer = page.getByRole('complementary', { name: 'Estimated cost' });
		expect(await share(page)).toBeLessThan(0.2);
		await expect(footer.locator('.total')).toHaveText('$0.051');
		await expect(footer.locator('.total')).toBeInViewport();
		await expect(footer.getByRole('textbox', { name: /^Stop at/ })).toBeInViewport();
		await expect(footer.getByRole('button', { name: /^Start/ })).toBeInViewport();
		await expect(footer.getByRole('button', { name: 'Save as a pipeline' })).toBeInViewport();
	});

	test('what stops Start is still said in the compact footer', async ({ page }) => {
		await withFiles(page, /^Translate a text/);
		const footer = page.getByRole('complementary', { name: 'Estimated cost' });
		await expect(footer.getByText('Choose the language to translate into.')).toBeInViewport();
		await expect(footer.getByRole('button', { name: /^Start/ })).toBeInViewport();
	});
});

test.describe('in a tall narrow window', () => {
	test.use({ viewport: { width: 640, height: 900 } });

	test('the footer keeps its usual layout', async ({ page }) => {
		await withFiles(page);
		const footer = page.getByRole('complementary', { name: 'Estimated cost' });
		const start = await footer.getByRole('button', { name: /^Start/ }).boundingBox();
		const save = await footer.getByRole('button', { name: 'Save as a pipeline' }).boundingBox();
		// Start above Save as a pipeline, as before.
		expect(save!.y).toBeGreaterThan(start!.y + start!.height - 1);
	});
});

test('a pipeline replaces another of its name only once the researcher agrees', async ({
	page
}) => {
	await withFiles(page);
	const footer = page.getByRole('complementary', { name: 'Estimated cost' });
	const name = footer.getByRole('textbox', { name: 'Name of the pipeline' });
	const save = async (as: string) => {
		await footer.getByRole('button', { name: 'Save as a pipeline' }).click();
		await name.fill(as);
		await name.press('Enter');
	};
	await save('Diaries');
	await expect(page.getByText('Saved as “Diaries”.')).toBeVisible();

	// Declined: nothing is saved, and the name typed stays, to be changed.
	const asked: string[] = [];
	page.once('dialog', (d) => {
		asked.push(d.message());
		void d.dismiss();
	});
	await save('diaries');
	await expect
		.poll(() => asked)
		.toEqual(['A pipeline is already called “Diaries”. Replace it with these settings?']);
	await expect(name).toHaveValue('diaries');

	page.once('dialog', (d) => void d.accept());
	await name.press('Enter');
	await expect(page.getByText('Saved as “diaries”.')).toBeVisible();
	await expect(name).toHaveCount(0);
	const kept = (saved: string) =>
		page
			.getByRole('main')
			.getByRole('button', { name: `Delete the pipeline “${saved}”`, exact: true });
	await expect(kept('diaries')).toHaveCount(1);
	await expect(kept('Diaries')).toHaveCount(0);
});
