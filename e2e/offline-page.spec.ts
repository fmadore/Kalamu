// Settings › Offline models laid out, against the sample data (`?mock&idle`): what is downloaded
// summed up at the top, the graphics processor before the first engine, each engine's
// downloaded models before those on offer, and Ollama pointed to at the end.

import { expect, test, type Page } from '@playwright/test';

async function offline(page: Page, extra = '') {
	await page.goto(`/?mock&idle${extra}&view=settings`);
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('tab', { name: 'Offline models' }).click();
	return main;
}

test('the page says what is downloaded, then the graphics processor, then the engines', async ({
	page
}) => {
	const main = await offline(page, '&graphics=two');
	// Whisper Large v3 Turbo, Cohere Transcribe 2 Nano, Speaker labelling, LightOnOCR-3 and
	// Gemma 4 E4B; English and French for Tesseract.
	await expect(main).toContainText('On this computer: 5 models and 2 languages for Tesseract,');
	const headings = await main.getByRole('heading', { level: 3 }).allTextContents();
	expect(headings[0]).toBe('Graphics processor');
	expect(headings[1]).toBe('Transcription with Whisper');
	await expect(
		main.getByRole('checkbox', { name: /^Run Whisper, the OCR and the language/ })
	).toBeVisible();
});

test('with nothing downloaded, the summary says so', async ({ page }) => {
	const main = await offline(page, '&keys=none&offline=none');
	await expect(main).toContainText('Nothing downloaded yet.');
});

test('within an engine, the models downloaded or part-downloaded come first', async ({ page }) => {
	const main = await offline(page);
	const names = (title: string) =>
		main
			.locator('h3', { hasText: title })
			.locator('xpath=following-sibling::*')
			.locator('.name strong');
	// Turbo is downloaded and Small stopped part-way: both before Large v3 and Base.
	const whisper = (await names('Transcription with Whisper').allTextContents()).slice(0, 4);
	expect(whisper).toEqual([
		'Whisper Large v3 Turbo',
		'Whisper Small',
		'Whisper Large v3',
		'Whisper Base'
	]);
	// Gemma 4 E4B is downloaded, E2B is not: the catalogue's order, kept.
	const gemma = main.locator('.model .name strong', { hasText: /^Gemma 4/ });
	await expect(gemma).toHaveText(['Gemma 4 E4B', 'Gemma 4 E2B']);
});

test('the closing block opens the servers, where Ollama is added', async ({ page }) => {
	const main = await offline(page);
	await expect(
		main.getByRole('heading', { level: 3, name: 'More models with Ollama' })
	).toBeVisible();
	await main.getByRole('button', { name: 'Add Ollama as a server', exact: true }).click();
	await expect(main.getByRole('tab', { name: 'Ollama and other servers' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
});

test('the decision model names its licence, which is not a free one, before its download', async ({
	page
}) => {
	const main = await offline(page);
	await expect(main.getByRole('heading', { name: 'Quick decisions', level: 3 })).toBeVisible();
	const licence = main.getByTestId('decision-licence');
	await expect(licence).toContainText('Not under a free licence');
	await expect(licence).toContainText('LFM Open License v1.0');
	await expect(licence).toContainText('under 10 million US dollars');
	await expect(licence.getByRole('link', { name: /Read the licence/ })).toHaveAttribute(
		'href',
		/^https:\/\/huggingface\.co\/LiquidAI\/d1-2B-GGUF\/blob\/[0-9a-f]{40}\/LICENSE$/
	);
	await expect(main.getByText('d1-2B', { exact: true })).toBeVisible();
});
