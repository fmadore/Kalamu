// What New job keeps when it is left before its job starts, to add a key in Settings say, against
// the sample data (`?mock`): the files still being read, the videos' links typed or being
// checked, what was set aside, and the ceiling typed at Start; and Start waiting for the files
// being read.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { heldBack, openMock, openView } from './helpers.js';

const files = (main: Locator) => main.getByRole('button', { name: /^Remove .*\.\w+$/ });
const start = (main: Locator) => main.getByRole('button', { name: /^Start(?! over)/ });
const ceiling = (main: Locator) => main.getByRole('textbox', { name: 'Stop at (USD)' });

async function leave(page: Page) {
	const jobs = page.getByRole('navigation', { name: 'Jobs' });
	await jobs.getByRole('button', { name: 'Settings' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Settings' })).toBeVisible();
}

async function comeBack(page: Page) {
	const jobs = page.getByRole('navigation', { name: 'Jobs' });
	await jobs.getByRole('button', { name: /^New job/ }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'New job' })).toBeVisible();
}

for (const when of ['while New job is left', 'once New job is back'] as const) {
	test(`files that finish being read ${when} are there`, async ({ page }) => {
		const main = await openMock(page);
		const letGo = await heldBack(page, 'inspect_files', 'waits');
		const reading = main.getByRole('region', { name: 'Files' }).getByText('Reading files…');
		await main.getByRole('button', { name: 'Add files', exact: true }).click();
		await expect(reading).toBeVisible();
		await leave(page);
		if (when === 'while New job is left') await letGo();
		await comeBack(page);
		if (when === 'once New job is back') {
			await expect(reading).toBeVisible();
			await letGo();
		}
		await expect(reading).toHaveCount(0);
		await expect(main.getByRole('complementary')).toContainText('2 files');
		await expect(files(main)).toHaveCount(2);
	});
}

test('Start waits for the files being read, and says so', async ({ page }) => {
	const main = await openMock(page);
	const add = main.getByRole('button', { name: 'Add files', exact: true });
	await add.click();
	// The estimate is in, which pushes Start down as it comes.
	await expect(main.getByRole('complementary')).toContainText(/\$0\.\d/);
	await expect(start(main)).toBeEnabled();
	const letGo = await heldBack(page, 'inspect_files', 'waits');
	const before = await start(main).boundingBox();
	await add.click();
	const waiting = main.getByRole('button', { name: /^Reading files…/ });
	await expect(waiting).toBeDisabled();
	// In the same place, so a click on its way to Start lands on nothing else.
	expect(await waiting.boundingBox()).toEqual(before);
	await letGo();
	await expect(start(main)).toBeEnabled();
});

test('the files set aside are still named when New job is back, until dismissed', async ({
	page
}) => {
	const main = await openMock(page, 'mixed-input');
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	const aside = main.getByText('Not added: imam-2024-03.m4a.');
	await expect(aside).toBeVisible();
	await leave(page);
	await comeBack(page);
	await expect(aside).toBeVisible();
	await main.getByRole('button', { name: 'Dismiss this message' }).click();
	await leave(page);
	await comeBack(page);
	await expect(aside).toHaveCount(0);
});

test.describe('videos by their links', () => {
	const LINK = 'https://youtu.be/abcdefghi01';

	async function links(page: Page) {
		const main = await openMock(page);
		await main.getByRole('button', { name: /^Read a YouTube video/ }).click();
		const field = main.getByRole('textbox', { name: 'YouTube links' });
		const video = main.getByRole('button', { name: 'Remove Prêche du vendredi 1' });
		return { main, field, video };
	}

	test('typed or being checked, they are there when New job is back', async ({ page }) => {
		const { field, video } = await links(page);
		await field.fill(LINK);
		await leave(page);
		await comeBack(page);
		await expect(field).toHaveValue(LINK);

		const letGo = await heldBack(page, 'inspect_links', 'waits');
		await field.press('Enter');
		await expect(field).toHaveValue('');
		await leave(page);
		await comeBack(page);
		await letGo();
		await expect(video).toBeVisible();
		await expect(field).toHaveValue('');
	});

	test('back in the field when they could not be checked', async ({ page }) => {
		const { main, field, video } = await links(page);
		const letGo = await heldBack(page, 'inspect_links', 'fails');
		await field.fill(LINK);
		await field.press('Enter');
		await expect(main.getByRole('alert')).toBeVisible();
		await expect(field).toHaveValue(LINK);
		await letGo();
		await field.press('Enter');
		await expect(video).toBeVisible();
		await expect(main.getByRole('alert')).toHaveCount(0);
	});
});

test('the ceiling typed at Start is kept, none included, until the form is emptied', async ({
	page
}) => {
	const main = await openMock(page, 'ceiling');
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	await expect(ceiling(main)).toHaveValue('5');
	for (const typed of ['2.5', '']) {
		await ceiling(main).fill(typed);
		await leave(page);
		await comeBack(page);
		await expect(ceiling(main)).toHaveValue(typed);
	}
	await main.getByRole('button', { name: 'Start over' }).click();
	await expect(ceiling(main)).toHaveValue('5');
});

test('the job starts with the ceiling typed before New job was left', async ({ page }) => {
	const main = await openMock(page, 'long');
	await page.evaluate(() => {
		const w = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
			__ceilings: unknown[];
		};
		w.__ceilings = [];
		const { invoke } = w.__TAURI_INTERNALS__;
		w.__TAURI_INTERNALS__.invoke = (cmd, args) => {
			if (cmd === 'set_job_ceiling') {
				w.__ceilings.push((args as { ceilingUsd: number | null }).ceilingUsd);
			}
			return invoke(cmd, args);
		};
	});
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	await ceiling(main).fill('2.5');
	await leave(page);
	await comeBack(page);
	await start(main).click();
	await expect
		.poll(() => page.evaluate(() => (window as unknown as { __ceilings: unknown[] }).__ceilings))
		.toEqual([2.5]);
});

test('the default ceiling set in Settings meanwhile is the one at Start', async ({ page }) => {
	const main = await openMock(page);
	await expect(ceiling(main)).toHaveValue('');
	await leave(page);
	await page.getByRole('tab', { name: 'Spending' }).click();
	const usual = main.getByRole('textbox', { name: 'Stop a job at (USD)' });
	await usual.fill('8');
	await usual.blur();
	await comeBack(page);
	await expect(ceiling(main)).toHaveValue('8');
});
