import { expect, test } from '@playwright/test';

test('adding a PDF and a recording offers the other task without changing the current one', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=new&mixed-input');
	const main = page.getByRole('main');
	const add = main.getByRole('button', { name: 'Add files', exact: true });
	const extract = main.getByRole('button', { name: /^Extract text/, pressed: true });
	await expect(add).toBeInViewport();
	await expect(extract).toBeVisible();
	expect(await add.evaluate((el) => el.getBoundingClientRect().top)).toBeLessThan(
		await extract.evaluate((el) => el.getBoundingClientRect().top)
	);
	await add.click();
	await expect(main.getByRole('button', { name: 'Remove bulletin-1957-06.pdf' })).toBeVisible();
	await expect(main.getByText(/Not added: imam-2024-03.m4a/)).toBeVisible();
	await expect(extract).toBeVisible();
	await expect(main.getByRole('button', { name: 'Transcribe audio instead' })).toBeVisible();
	const summary = main.getByRole('complementary');
	await expect(summary).toContainText('1 file');
	await expect(summary).toContainText('Google Gemini');
	await expect(summary).toContainText('.txt');
});

test('the destination follows the selected model even with other offline models installed', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	const summary = main.getByRole('complementary');
	await expect(summary).toContainText('2 files');
	await expect(summary).toContainText('Google Gemini');
	await expect(summary).toContainText('$0.051');
	const models = main.getByRole('region', { name: /^Which model should do the work/ });
	await models.getByRole('button', { name: 'Provider', exact: true }).click();
	await models
		.getByRole('combobox', { name: 'Provider' })
		.selectOption({ label: 'OCR models (on this computer)' });
	await expect(summary).toContainText('Stays on this computer');
	await expect(summary).not.toContainText('Google Gemini');
});

test('opening Speed and batching leaves the pace unchanged until Cheaper is chosen', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	const summary = main.getByRole('complementary');
	const cheaper = main.getByRole('radio', { name: /^Cheaper/ });
	await expect(summary).toContainText('$0.051');
	await expect(cheaper).toBeHidden();
	await main.getByText('Speed and batching', { exact: true }).click();
	await expect(cheaper).not.toBeChecked();
	await expect(summary).toContainText('$0.051');
	await cheaper.check();
	await expect(summary).toContainText('Cheaper (batch)');
	await expect(summary).toContainText('$0.026');
});

test('with no key or installed model, New job says so and what the job still waits for', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=new&keys=none&offline=none');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	const summary = main.getByRole('complementary');
	await expect(summary.getByRole('button', { name: /^Start/ })).toBeDisabled();
	await expect(
		main.getByText('Nothing can run yet: add an API key or download an offline model in Settings.')
	).toBeVisible();
	// Tesseract is suggested: it needs no key, only the languages, whose data is then downloaded.
	await expect(summary.locator('#start-blocker')).toHaveText(
		'Tesseract 5 does not detect the language: choose the languages of the documents.'
	);
});
