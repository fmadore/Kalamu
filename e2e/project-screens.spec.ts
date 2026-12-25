// A project's screens, against the sample data (`?mock`): the documents table keeps to its
// place at every width, the dictionary's names are drawn as links, each tab has a heading, and
// *To check* and a run say what they have to say to everyone (#585).

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';
import { projects as en } from '../src/lib/i18n/en/projects.js';
import { projects as fr } from '../src/lib/i18n/fr/projects.js';

for (const [lang, words] of [
	['en', en],
	['fr', fr]
] as const) {
	test(`the documents table keeps to its place at every width (${lang})`, async ({ page }) => {
		await openView(page, 'project', `&lang=${lang}`);
		const main = page.getByRole('main');
		const table = main.getByRole('table');
		// A long tag wraps in its chip rather than push the table out.
		await table.getByRole('checkbox', { name: words.select('Bulletin, May 1957') }).check();
		await main.getByRole('button', { name: words.organise }).click();
		const dialog = page.getByRole('dialog');
		await dialog
			.getByRole('combobox', { name: words.addTag })
			.fill('Correspondance administrative du gouverneur');
		await dialog.getByRole('button', { name: words.tagButton, exact: true }).click();
		await page.keyboard.press('Escape');
		await expect(dialog).toBeHidden();
		await expect(
			table.getByRole('button', { name: /^Correspondance administrative/ })
		).toBeVisible();

		// How far the table goes past its place, whose right edge is the filters' above it.
		const past = () =>
			table.evaluate((t) => {
				const place = document.querySelector('.table-filters')!.getBoundingClientRect();
				return t.getBoundingClientRect().right - place.right;
			});
		for (const width of [427, 640, 800, 900, 1000, 1100, 1280, 1440]) {
			await page.setViewportSize({ width, height: 800 });
			await expect.poll(past, `at ${width} px`).toBeLessThanOrEqual(0);
		}
		// Wide enough, it shows every column.
		await expect(table.getByRole('columnheader', { name: words.columnKind })).toBeVisible();
		await page.setViewportSize({ width: 1000, height: 800 });
		await expect(table.getByRole('columnheader', { name: words.columnKind })).toBeHidden();
	});
}

test('the dictionary’s names are drawn as links, not as the system’s buttons', async ({ page }) => {
	await openView(page, 'project');
	await page.getByRole('button', { name: 'Dictionary' }).click();
	const name = page
		.getByRole('main')
		.getByRole('button', { name: /Moussa Traoré/ })
		.first();
	await expect(name).toBeVisible();
	await expect(name).toHaveCSS('border-top-width', '0px');
	await expect(name).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
});

test('a project’s Search, Timeline and Map have a heading to jump to', async ({ page }) => {
	await openView(page, 'project');
	const main = page.getByRole('main');
	for (const name of ['Search', 'Timeline', 'Map']) {
		await main.getByRole('button', { name, exact: true }).click();
		await expect(main.getByRole('heading', { level: 2, name, exact: true })).toBeVisible();
	}
});

test('what to check says why each page is there after its name', async ({ page }) => {
	await openView(page, 'queue');
	const main = page.getByRole('main');
	const row = main.getByRole('button', {
		name: 'Open Bulletin, May 1957, Page 3, in the review'
	});
	await expect(row).toHaveAccessibleDescription(
		/^Stopped at the model’s length limit.*Not reviewed yet.*claude-opus-5-5 · Bulletin, May 1957 Preferred$/
	);
	// So is the note an item was kept aside with.
	await main.getByRole('button', { name: 'Keep aside Bulletin, May 1957, Page 3' }).click();
	await main.getByRole('textbox', { name: 'Note' }).fill('Ask the archivist about the stamp');
	await main.getByRole('button', { name: 'Keep aside', exact: true }).click();
	await expect(row).toHaveAccessibleDescription(/Ask the archivist about the stamp/);
});

test('a step that waits its turn is not drawn as a warning', async ({ page }) => {
	await openView(page, 'run');
	const main = page.getByRole('main');
	await expect(main.getByText('Starts when step 1 is done.')).not.toHaveClass(/notice/);
	await expect(main.getByText(/^Review and correct its results/)).toHaveClass(/notice/);
});
