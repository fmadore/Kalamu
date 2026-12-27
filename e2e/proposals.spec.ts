// The merges a model proposes in a project's dictionary, against the sample data (`?mock`), in
// both engines. The same names may be proposed in two fields, a place's and people's say (#648):
// they are two proposals, and what is changed in one (the label typed, a name left out, turning
// it down) is not changed in the other.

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
