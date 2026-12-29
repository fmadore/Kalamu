// An offline model not downloaded (#379), against the sample data (`?mock`: LightOnOCR-3 is
// downloaded, GLM-OCR is not): the model menu says which are not on this computer, and Start
// stays off while one is chosen, saying why and opening Settings › Offline models.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('a model not downloaded is marked, and Start waits for it', async ({ page }) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const provider = setups.getByRole('combobox', { name: 'Provider' });
	const model = setups.getByRole('combobox', { name: 'Model' }).first();

	// The engine's own choice is downloaded: nothing said.
	await provider.selectOption({ label: 'OCR models (on this computer)' });
	await expect(model).toHaveText(/LightOnOCR-3 1B/);
	await expect(model).not.toHaveText(/not downloaded/);
	const summary = main.getByRole('complementary');
	await expect(summary.getByText(/is not on this computer yet/)).toHaveCount(0);

	// The other is marked in the list, and choosing it holds Start.
	await model.click();
	const option = page.getByRole('option', { name: /^GLM-OCR \(not downloaded\)/ });
	await expect(option).toBeVisible();
	await option.click();
	await expect(model).toHaveText(/GLM-OCR \(not downloaded\)/);
	await expect(
		summary.getByText(
			'GLM-OCR is not on this computer yet: download it in Settings › Offline models, or choose another model.'
		)
	).toBeVisible();
	await expect(summary.getByRole('button', { name: /^Start/ })).toBeDisabled();

	await summary.getByRole('button', { name: 'Download in Settings', exact: true }).click();
	await expect(main.getByRole('tab', { name: 'Offline models' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
});

test('Cohere Transcribe 2 appears in Settings and New job for audio transcription', async ({
	page
}) => {
	await openView(page, 'new');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Provider', exact: true }).click();
	const provider = setups.getByRole('combobox', { name: 'Provider' });
	const model = setups.getByRole('combobox', { name: 'Model' }).first();

	await provider.selectOption({ label: 'Cohere Transcribe (on this computer)' });
	await expect(model).toHaveText(/Cohere Transcribe 2 Nano/);
	await expect(model).not.toHaveText(/not downloaded/);

	await model.click();
	const full = page.getByRole('option', { name: /^Cohere Transcribe 2 \(not downloaded\)/ });
	await expect(full).toBeVisible();
	await full.click();
	const summary = main.getByRole('complementary');
	await expect(summary.getByRole('button', { name: /^Start/ })).toBeDisabled();
	await summary.getByRole('button', { name: 'Download in Settings', exact: true }).click();
	await expect(
		main.getByRole('heading', { level: 3, name: 'Transcription with Cohere Transcribe 2' })
	).toBeVisible();
	await expect(main).toContainText('Cohere Transcribe 2 Nano');
});

for (const engine of [
	{
		provider: 'GigaAM',
		model: /GigaAM Multilingual v2/,
		section: 'Transcription with GigaAM Multilingual',
		goodFor: /Good for: interviews and broadcasts in Central Asian languages/
	},
	{
		provider: 'Omnilingual ASR',
		model: /Omnilingual ASR 1B/,
		section: 'Transcription with Omnilingual ASR',
		goodFor: /Good for: interviews and broadcasts in the languages of West Africa/
	}
]) {
	test(`${engine.provider} waits for its download, and Settings says what it is good for`, async ({
		page
	}) => {
		await openView(page, 'new');
		const main = page.getByRole('main');
		await main.getByRole('button', { name: /^Transcribe audio/ }).click();
		const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
		await setups.getByRole('button', { name: 'Provider', exact: true }).click();
		await setups
			.getByRole('combobox', { name: 'Provider' })
			.selectOption({ label: `${engine.provider} (on this computer)` });
		await expect(setups.getByRole('combobox', { name: 'Model' }).first()).toHaveText(engine.model);
		await expect(setups).toContainText('Good for:');
		await main
			.getByRole('complementary')
			.getByRole('button', { name: 'Download in Settings', exact: true })
			.click();
		await expect(main.getByRole('heading', { level: 3, name: engine.section })).toBeVisible();
		await expect(main).toContainText(engine.goodFor);
	});
}
