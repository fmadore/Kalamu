// Settings › Ollama and other servers: Ollama found on this computer and added in one click (#374), against
// the sample data (`?mock`, `src/lib/dev/mockOllama.ts`): with `?ollama-here` Ollama answers at
// its usual address until a server there is added; without it nothing answers, and only a link
// to the guide shows.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

test('Ollama found on this computer fills the form, connects, and is no longer said once added', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers', '&ollama-here');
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

test('a suggested model is downloaded by Ollama on this computer, then tried and added', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers', '&ollama-here');
	await main.getByRole('button', { name: 'Add it' }).click();
	await expect(main.getByRole('heading', { name: 'Download a model' })).toBeVisible();
	await expect(
		main.getByText(/Ollama downloads the model from ollama\.com, not Kalamu/)
	).toBeVisible();

	// Each model says what it is for and its size before anything starts; the first
	// EmbeddingGemma on the server (embeddinggemma:latest) is another model, so version 2 is
	// still offered.
	await expect(
		main.getByText(
			'Suggested for reading pages and analyses, corrections and translations · 4.6 GB to download · for a computer with 8 GB of memory or more'
		)
	).toBeVisible();
	await expect(main.getByRole('button', { name: 'Download qwen3:4b' })).toBeVisible();
	await expect(
		main.getByText(
			'Suggested for reading pages and analyses, corrections and translations · 18.7 GB to download · for a computer with 32 GB of memory or more'
		)
	).toBeVisible();
	await expect(main.getByRole('button', { name: 'Download embeddinggemma:latest' })).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Download embeddinggemma-2:270m' })).toBeVisible();
	await expect(
		main.getByText(
			'Suggested for the search by meaning · 304 MB to download · for a computer with 8 GB of memory or more'
		)
	).toBeVisible();
	await expect(main.getByRole('button', { name: 'Download mistral-5-nano:95b-a7b' })).toBeVisible();
	await expect(
		main.getByText(
			'Suggested for analyses, corrections and translations · 53.0 GB to download · for a computer with 96 GB of memory or more · thinks before it answers, so it is slower'
		)
	).toBeVisible();
	await expect(
		main.getByRole('button', { name: 'Download nemotron-3.5-decision:8b' })
	).toBeVisible();
	await expect(
		main.getByText(
			'Suggested for quick decisions · 8.9 GB to download · for a computer with 16 GB of memory or more'
		)
	).toBeVisible();

	await main.getByRole('button', { name: 'Download gemma4:e2b' }).click();
	await expect(main.getByText(/^Downloading… .* of 4\.6 GB$/)).toBeVisible();
	// One download at a time.
	await expect(main.getByRole('button', { name: 'Download qwen3:4b' })).toBeDisabled();

	// Once there, the model is listed, ticked and tried as any other; the line says so once
	// the trial is over, no longer that it is being tried.
	await expect(
		main.getByText(
			'gemma4:e2b is on this computer and was tried: the list above says what it does.'
		)
	).toBeVisible({ timeout: 10_000 });
	await expect(main.getByRole('checkbox', { name: /gemma4:e2b/ })).toBeChecked();
	await expect(main.getByText('offered for text extraction', { exact: true })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Download gemma4:e2b' })).toHaveCount(0);

	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(
		main.getByText('“Ollama on this computer” is saved.', { exact: false })
	).toBeVisible();
});

test('a download stopped says that Ollama keeps what came down', async ({ page }) => {
	const main = await openView(page, 'settings-servers', '&ollama-here&pull-slow');
	await main.getByRole('button', { name: 'Add it' }).click();
	await main.getByRole('button', { name: 'Download qwen3:4b' }).click();
	await expect(main.getByText(/^Downloading… .* of 2\.5 GB$/)).toBeVisible();
	await main.getByRole('button', { name: 'Stop' }).click();
	await expect(
		main.getByText(
			'Stopped. Ollama keeps what it downloaded: Download again goes on from where it stopped.'
		)
	).toBeVisible();
	await expect(main.getByRole('button', { name: 'Download qwen3:4b' })).toBeEnabled();
	await expect(main.getByRole('checkbox', { name: /qwen3:4b/ })).toHaveCount(0);
});

test('no download is offered for a server on the network', async ({ page }) => {
	const main = await openView(page, 'settings-servers');
	await main.getByRole('button', { name: 'Add a server' }).click();
	await main.getByRole('textbox', { name: 'Name' }).fill('Lab Ollama');
	await main.getByRole('textbox', { name: 'Address' }).fill('http://192.168.1.20:11434');
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(main.getByText('Ollama 0.40.18, on the network at 192.168.1.20.')).toBeVisible();
	await expect(main.getByRole('heading', { name: 'Download a model' })).toHaveCount(0);
});

test('nothing answering on this computer leaves only a link to the guide', async ({ page }) => {
	const main = await openView(page, 'settings-servers');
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

test('a server through an SSH tunnel is said to be on another computer, its download kept on its disk', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await main.getByRole('button', { name: 'Add a server' }).click();
	await main.getByRole('textbox', { name: 'Name' }).fill('Mac mini');
	const box = main.getByRole('checkbox', {
		name: 'This address leads to another computer (for example an SSH tunnel)'
	});
	// Only for an address on this computer: for one on the network it would mean nothing.
	await main.getByRole('textbox', { name: 'Address' }).fill('http://192.168.1.20:11434');
	await expect(box).toHaveCount(0);
	await main.getByRole('textbox', { name: 'Address' }).fill('http://localhost:11435');
	await expect(box).not.toBeChecked();
	await box.check();
	await main.getByRole('spinbutton', { name: 'The server’s memory' }).fill('16');
	await main.getByRole('button', { name: 'Connect' }).click();

	await expect(main.getByText('Ollama 0.40.18, on another computer.')).toBeVisible();
	await expect(main.getByRole('heading', { name: 'Download a model' })).toBeVisible();
	await expect(
		main.getByText(/keeps it on the server’s own disk; Kalamu cannot see how much room/)
	).toBeVisible();
	await expect(main.getByText(/^Chosen for the server’s 16 GB of memory/)).toBeVisible();
	await expect(main.getByText(/fits the server’s memory/).first()).toBeVisible();
	await expect(main.getByText(/needs more memory than the server has/).first()).toBeVisible();
});
