// Settings › Other servers: Ollama found on this computer and added in one click (#374), against
// the sample data (`?mock`, `src/lib/dev/mockOllama.ts`): with `?ollama-here` Ollama answers at
// its usual address until a server there is added; without it nothing answers, and only a link
// to the guide shows.

import { expect, test, type Locator, type Page } from '@playwright/test';

async function open(page: Page, query = ''): Promise<Locator> {
	await page.goto(`/?mock&view=settings-servers${query}`);
	await page.waitForLoadState('networkidle');
	return page.getByRole('main');
}

test('Ollama found on this computer fills the form, connects, and is no longer said once added', async ({
	page
}) => {
	const main = await open(page, '&ollama-here');
	await expect(main.getByText('Ollama is running on this computer.')).toBeVisible();
	await main.getByRole('button', { name: 'Add it' }).click();

	// The name and address filled, and the models listed at once, through the usual path.
	await expect(main.getByRole('textbox', { name: 'Name' })).toHaveValue('Ollama on this computer');
	await expect(main.getByRole('textbox', { name: 'Address' })).toHaveValue(
		'http://localhost:11434'
	);
	await expect(main.getByText('Ollama 0.40.18, on this computer.')).toBeVisible();
	await expect(main.getByRole('heading', { name: 'Models on this server' })).toBeVisible();
	// The line gives way to the form.
	await expect(main.getByText('Ollama is running on this computer.')).toHaveCount(0);

	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(
		main.getByText('“Ollama on this computer” is saved.', { exact: false })
	).toBeVisible();
	await main.getByRole('button', { name: 'Done' }).click();

	// Added: not said again, under any name of this computer.
	await expect(main.getByRole('heading', { name: 'Ollama on this computer' })).toBeVisible();
	await expect(main.getByText('Ollama is running on this computer.')).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Add it' })).toHaveCount(0);
});

test('nothing answering on this computer leaves only a link to the guide', async ({ page }) => {
	const main = await open(page);
	await expect(main.getByText('No server added yet.')).toBeVisible();
	await expect(
		main.getByRole('link', { name: 'Ollama on this computer: how to install it' })
	).toHaveAttribute(
		'href',
		'https://kalamu.frederickmadore.com/guide/other-servers.html#before-you-start'
	);
	await expect(main.getByText('Ollama is running on this computer.')).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Add it' })).toHaveCount(0);
});
