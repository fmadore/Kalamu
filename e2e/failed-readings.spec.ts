// What a screen does when a reading fails or two overlap, and where the keyboard goes when the
// button it was on goes, against the sample data (`?mock`) in both engines: a job that cannot be
// read says why and is read again; *Documents like this one* that fails closes and can be asked again;
// files added twice while they are read are listed once; and *Clear* and *Delete* in a table's
// selection leave the keyboard in the table.

import { expect, test, type Page } from '@playwright/test';
import { openMock, openView } from './helpers.js';

test.describe.configure({ timeout: 60_000 });

/** Makes a command fail, or wait, until the function given back is called. */
async function heldBack(page: Page, cmd: string, how: 'fails' | 'waits') {
	await page.evaluate(
		({ cmd, how }) => {
			const w = window as unknown as {
				__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
				__letGo: () => void;
				__held: number;
			};
			w.__held = 0;
			const { invoke } = w.__TAURI_INTERNALS__;
			let held = true;
			let release: () => void;
			const released = new Promise<void>((resolve) => (release = resolve));
			w.__letGo = () => {
				held = false;
				release();
			};
			w.__TAURI_INTERNALS__.invoke = async (name, args) => {
				if (name === cmd && held && how === 'fails') throw { id: 'job.database', detail: 'disk' };
				const answer = await invoke(name, args);
				if (name === cmd && held) {
					w.__held++;
					await released;
				}
				return answer;
			};
		},
		{ cmd, how }
	);
	return () => page.evaluate(() => (window as unknown as { __letGo: () => void }).__letGo());
}

test('a job that cannot be read says why, and is read again', async ({ page }) => {
	const main = await openView(page, 'jobs');
	const letGo = await heldBack(page, 'get_job', 'fails');
	const jobs = page.getByRole('navigation', { name: 'Jobs' });
	const name = "L'Afrique française, 1931";
	await jobs.getByRole('button', { name: new RegExp(`^${name}`) }).click();
	await expect(main.getByRole('alert')).toBeVisible();
	await expect(main.getByRole('heading', { level: 1 })).toHaveText(name);
	await letGo();
	await main.getByRole('button', { name: 'Try again' }).click();
	await expect(main.getByRole('alert')).toHaveCount(0);
	await expect(main.getByRole('heading', { level: 1 })).toHaveText(name);
	await expect(main.getByRole('button', { name: `Actions for “${name}”` })).toBeVisible();
});

test('the documents like one closes when it fails, and can be asked again', async ({ page }) => {
	const main = await openMock(page, 'view=search&meaning=ready&docs=12');
	await main.getByRole('button', { name: 'Meaning', exact: true }).click();
	await main.getByRole('searchbox', { name: 'Question or description' }).fill('the mosque');
	await main.getByRole('search').getByRole('button', { name: 'Search' }).click();
	const similar = main.getByRole('button', { name: 'Documents like this one' }).first();
	await expect(similar).toBeVisible();
	const letGo = await heldBack(page, 'meaning_neighbours', 'fails');
	await similar.click();
	await expect(main.getByRole('alert')).toBeVisible();
	await expect(similar).toHaveAttribute('aria-expanded', 'false');
	await letGo();
	await similar.click();
	await expect(similar).toHaveAttribute('aria-expanded', 'true');
	await expect(main.locator('.alike').first()).toBeVisible();
	await expect(main.getByRole('alert')).toHaveCount(0);
});

test('files added twice while they are read are listed once', async ({ page }) => {
	const main = await openMock(page);
	const letGo = await heldBack(page, 'inspect_files', 'waits');
	const held = () => page.evaluate(() => (window as unknown as { __held: number }).__held);
	const add = main.getByRole('button', { name: 'Add files', exact: true });
	await add.click();
	await expect.poll(held).toBe(1);
	await expect(main.getByText('Reading files…')).toBeVisible();
	await add.click();
	await expect.poll(held).toBe(2);
	const failures: Error[] = [];
	page.on('pageerror', (e) => failures.push(e));
	await letGo();
	await expect(main.getByText('Reading files…')).toHaveCount(0);
	const removes = main.getByRole('button', { name: /^Remove .*\.\w+$/ });
	await expect(removes.first()).toBeVisible();
	const names = await removes.evaluateAll((all) => all.map((b) => b.getAttribute('aria-label')));
	expect(new Set(names).size).toBe(names.length);
	const files = names.length === 1 ? '1 file' : `${names.length} files`;
	await expect(main.getByRole('complementary')).toContainText(files);
	expect(failures).toEqual([]);
});

test('Clear in the dictionary leaves the keyboard on the row that was ticked', async ({ page }) => {
	const main = await openView(page, 'project');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	const boxes = main.getByRole('table').locator('tbody td.check input');
	await boxes.nth(1).focus();
	await page.keyboard.press('Space');
	const bar = main.getByRole('toolbar');
	await bar.getByRole('button', { name: 'Clear' }).focus();
	await page.keyboard.press('Enter');
	await expect(bar).toHaveCount(0);
	await expect(boxes.nth(1)).toBeFocused();

	// What the bar does ends the choice too: the keyboard stays in the table.
	await page.keyboard.press('Space');
	await bar.getByRole('button', { name: 'Mark reviewed' }).focus();
	await page.keyboard.press('Enter');
	await expect(bar).toHaveCount(0);
	await expect(boxes.nth(1)).toBeFocused();
});

test('Clear and Delete in All jobs leave the keyboard in the table', async ({ page }) => {
	const main = await openMock(page, 'idle&view=jobs');
	await page
		.getByRole('navigation', { name: 'Jobs' })
		.getByRole('button', { name: /^All jobs/ })
		.click();
	const rows = main.getByRole('table').locator('tbody tr');
	const boxes = rows.locator('td.check input');
	await boxes.nth(2).focus();
	await page.keyboard.press('Space');
	const bar = main.getByRole('toolbar');
	await bar.getByRole('button', { name: 'Clear' }).focus();
	await page.keyboard.press('Enter');
	await expect(bar).toHaveCount(0);
	await expect(boxes.nth(2)).toBeFocused();

	// A job deleted: the one after it takes its place, and the keyboard.
	const count = await rows.count();
	await page.keyboard.press('Space');
	page.once('dialog', (dialog) => void dialog.accept());
	await bar.getByRole('button', { name: 'Delete' }).focus();
	await page.keyboard.press('Enter');
	await expect(bar).toHaveCount(0);
	await expect(rows).toHaveCount(count - 1);
	await expect(boxes.nth(2)).toBeFocused();
});
