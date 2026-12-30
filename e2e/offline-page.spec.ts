// Settings › Offline models laid out, against the sample data (`?mock&idle`): what is downloaded
// summed up at the top, the graphics processor before the first engine, each engine's
// downloaded models before those on offer, and Ollama pointed to at the end.

import { expect, test, type Page } from '@playwright/test';
import { openMock } from './helpers.js';

async function offline(page: Page, extra = '') {
	await openMock(page, `idle${extra}&view=settings`);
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
	const main = await openMock(page, 'idle&keys=none&offline=none&view=settings');
	await main.getByRole('button', { name: 'Use a model on this computer' }).click();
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
	// Gemma 4 E4B and E2B (the 8 GB laptop tier) are shown directly; the larger RAM-tiered
	// language models (16 GB, 32 GB, 64 GB) live in the picker so Settings stays uncluttered.
	const gemma = main.locator('.model .name strong', { hasText: /^Gemma 4/ });
	await expect(gemma).toHaveText(['Gemma 4 E4B', 'Gemma 4 E2B']);

	// Opening the RAM-tiered picker reveals the 16 GB, 32 GB, 64 GB, and 96 GB tiers with usability pills.
	await main.getByRole('searchbox', { name: 'Choose a larger language model' }).click();
	await expect(main.getByText('Recommended for 16 GB memory or more')).toBeVisible();
	await expect(main.getByText('Recommended for 32 GB memory or more')).toBeVisible();
	await expect(main.getByText('Recommended for 64 GB memory or more')).toBeVisible();
	await expect(main.getByText('Recommended for 96 GB memory or more')).toBeVisible();
	await expect(main.getByRole('button', { name: /Gemma 4 12B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /AfriqueQwen 8B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /Sunflower 9B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /Gemma 4 26B-A4B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /Gemma 4 31B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /Qwen 4 35B-A3B/ })).toBeVisible();
	await expect(main.getByRole('button', { name: /Mistral 5 Nano/ })).toBeVisible();

	const llmLicence = main.getByTestId('llm-licence');
	await expect(llmLicence).toContainText('Not under a free licence (Mistral 5 Nano)');
	await expect(llmLicence).toContainText('Mistral 5 Ecosystem Open-Weight License');
	await expect(llmLicence).toContainText('1 billion US dollars');
	await expect(llmLicence.getByRole('link', { name: /Read the licence/ })).toHaveAttribute(
		'href',
		/^https:\/\/huggingface\.co\/ggml-org\/NemoChonk-Nano-95B-A7B-Preview-GGUF\/blob\/[0-9a-f]{40}\/LICENSE\.md$/
	);

	// Choosing a red-tier model on a 16 GB machine asks for confirmation instead of starting blind.
	await main.getByRole('button', { name: /Qwen 4 35B-A3B/ }).click();
	await expect(main.getByRole('alert')).toContainText(
		'Qwen 4 35B-A3B is recommended for 64 GB of memory or more, and this computer has 16 GB.'
	);
	await main.getByRole('button', { name: 'Cancel', exact: true }).click();
	await expect(main.getByRole('alert')).toHaveCount(0);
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
	const decision = main.locator('.model').filter({ has: page.getByText('d1-2B', { exact: true }) });
	await expect(decision).toBeVisible();
	await expect(decision.getByRole('button', { name: 'Download', exact: true })).toBeVisible();
	const nemotron = main
		.locator('.model')
		.filter({ has: page.getByText('Nemotron 3.5 Decision 8B', { exact: true }) });
	await expect(nemotron).toBeVisible();
	await expect(nemotron.getByRole('button', { name: 'Download', exact: true })).toBeVisible();
});
