// How a server's model runs and how long a page takes there (#375), against the sample data
// (`?mock`, `src/lib/dev/mockLoads.ts`): gemma3:12b is held partly in the graphics memory, as in
// Ollama's documented `/api/ps` answer; once it has read pages, New job says how long a page took.

import { expect, test, type Locator, type Page } from '@playwright/test';

async function open(page: Page): Promise<Locator> {
	await page.goto('/?mock&view=settings-servers');
	await page.waitForLoadState('networkidle');
	return page.getByRole('main');
}

/** Picks gemma3:12b of the servers in New job's first set-up, files added. */
async function pickServerModel(page: Page, main: Locator) {
	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^New job/ })
		.click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	await page
		.getByRole('listbox', { name: 'Model' })
		.getByRole('group', { name: 'Other servers' })
		.getByRole('option', { name: /^gemma3:12b/ })
		.click();
}

test('a model partly in the graphics memory is said so after its trial, on its job, and its pace in New job', async ({
	page
}) => {
	const main = await open(page);
	await main.getByRole('button', { name: 'Add a server' }).click();
	await main.getByRole('textbox', { name: 'Name' }).fill('Desk');
	await main.getByRole('textbox', { name: 'Address' }).fill('http://localhost:11434');
	await main.getByRole('button', { name: 'Connect' }).click();
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	const slowed =
		'Only 62% of gemma3:12b (10.3 GB) fits in the graphics memory; the rest runs on the processor, which slows every page. A smaller model, or a lower “Reads up to”, lets it fit.';
	await expect(main.getByText(slowed)).toBeVisible();
	await expect(main.getByText(/^reads up to 16,384 tokens · stays loaded until /)).toBeVisible();
	await main.getByRole('button', { name: 'Done' }).click();

	// No page read on it yet: New job says nothing of its pace.
	await pickServerModel(page, main);
	const estimate = page.getByRole('complementary').filter({ hasText: 'Estimated cost' });
	await expect(estimate).toContainText('nothing to pay, on this computer');
	await expect(estimate).not.toContainText('a page on this server');

	// Started: once the first page has loaded it, the job's page says how it runs.
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect(main.getByRole('button', { name: 'Pause' })).toBeVisible();
	await expect(main.getByText(slowed)).toBeVisible();
	await main.getByRole('button', { name: 'Pause' }).click();

	// Pages read: New job says how long one took, the loading apart, and neither the model name
	// nor its pace sentence is crushed beside "nothing to pay, on this computer".
	await pickServerModel(page, main);
	await expect(estimate).toContainText(
		'about 14 s a page on this server, and 9.5 s more for the first while the model loads'
	);
	const modelBox = await estimate.locator('.model-name').first().boundingBox();
	const paceBox = await estimate.locator('.pace').first().boundingBox();
	expect(modelBox && modelBox.width).toBeGreaterThan(100);
	expect(paceBox && paceBox.width).toBeGreaterThan(120);
});
