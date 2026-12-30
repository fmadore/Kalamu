// The merges a model proposes in a project's dictionary, against the sample data (`?mock`), in
// both engines. The same names may be proposed in two fields, a place's and people's say (#648):
// they are two proposals, and what is changed in one (the label typed, a name left out, turning
// it down) is not changed in the other. A field too long for the model chosen goes in several
// requests, counted again when another is chosen.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('the same names proposed in two fields are two proposals, each left as it is', async ({
	page
}) => {
	const main = await openView(page, 'project', '&same-names');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	const field = main.getByRole('combobox', { name: 'Field' });
	const mosque = main
		.getByRole('listitem')
		.filter({ hasText: 'The French and English names of one mosque.' });
	const label = mosque.getByRole('textbox');
	const second = mosque.getByRole('checkbox', { name: 'Touba Mosque' });
	for (const name of ['people', 'places']) {
		await field.selectOption(name);
		await main.getByRole('button', { name: 'Ask a model to propose merges' }).click();
		await main.getByRole('button', { name: 'Send', exact: true }).click();
		await expect(label).toHaveValue('Mosquée de Touba');
	}

	// Changed among the places, not among the people.
	await label.fill('Grande Mosquée de Touba');
	await second.uncheck();
	await field.selectOption('people');
	await expect(label).toHaveValue('Mosquée de Touba');
	await expect(second).toBeChecked();
	await mosque.getByRole('button', { name: 'Turn down' }).click();
	await expect(mosque).toHaveCount(0);
	await field.selectOption('places');
	await expect(label).toHaveValue('Grande Mosquée de Touba');
	await expect(second).not.toBeChecked();
});

test('the requests announced are those the model chosen is sent', async ({ page }) => {
	const main = await openView(page, 'project');
	// A field that a model on this computer reads in three requests, and a company's in one.
	await page.evaluate(() => {
		const { __TAURI_INTERNALS__: shell } = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
		};
		const { invoke } = shell;
		shell.invoke = async (cmd, args) => {
			const answer = await invoke(cmd, args);
			if (cmd !== 'dictionary_plan') return answer;
			const { setup } = args as { setup: { provider: string } };
			const plan = answer as { sources: { id: string }[] };
			const parts = setup.provider === 'local-llm' ? ['a', 'b', 'c'] : ['a'];
			return { ...plan, sources: parts.map((id) => ({ ...plan.sources[0], id })) };
		};
	});
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	const merges = main.getByRole('region', { name: 'Proposed merges' });
	await merges.getByRole('button', { name: 'Ask a model to propose merges' }).click();
	const provider = merges.getByRole('combobox', { name: 'Provider' });
	await provider.selectOption('gemini');
	await expect(merges.getByText(/are sent in one request/)).toBeVisible();
	await provider.selectOption('local-llm');
	await expect(merges.getByText(/they are sent in 3 requests/)).toBeVisible();
	await provider.selectOption('gemini');
	await expect(merges.getByText(/are sent in one request/)).toBeVisible();
});
