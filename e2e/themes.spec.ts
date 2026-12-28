// A project's Themes tab, against the sample data (`?mock`), in both engines: a synthesis that
// arrives once another theme is open stays with the theme it was made for, which shows it when
// it is opened again; and a project exported for QDA software names the documents its file could
// not hold, with why.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

/** Holds back the answer to a synthesis until the function given back is called. */
async function heldSynthesis(page: Page): Promise<() => Promise<void>> {
	await page.evaluate(() => {
		const held = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
			__letGo: () => void;
		};
		const { invoke } = held.__TAURI_INTERNALS__;
		const wait = new Promise<void>((resolve) => (held.__letGo = resolve));
		held.__TAURI_INTERNALS__.invoke = async (cmd, args) => {
			const answer = await invoke(cmd, args);
			if (cmd === 'synthesise_theme') await wait;
			return answer;
		};
	});
	return () => page.evaluate(() => (window as unknown as { __letGo: () => void }).__letGo());
}

test('a synthesis stays with the theme it was made for', async ({ page }) => {
	const main = await openView(page, 'project');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Themes' })
		.click();
	const letGo = await heldSynthesis(page);
	const table = main.getByRole('table');
	const [first, second] = ['Apprentissage et transmission', 'Entraide financière (tontine)'];
	const opened = (theme: string) => main.getByRole('region', { name: `Quotations for “${theme}”` });
	const said = (theme: string) => opened(theme).getByText(`Across interviews, ${theme} centres`);

	await table.getByRole('button', { name: first, exact: true }).click();
	await opened(first)
		.getByRole('button', { name: /^Synthesise across interviews/ })
		.click();
	await opened(first).getByRole('button', { name: 'Generate verified synthesis' }).click();
	await expect(opened(first).getByRole('button', { name: /^Synthesising/ })).toBeVisible();

	// Another theme opened meanwhile: its own synthesis can be asked for, and it shows none.
	await table.getByRole('button', { name: second, exact: true }).click();
	await opened(second)
		.getByRole('button', { name: /^Synthesise across interviews/ })
		.click();
	await expect(
		opened(second).getByRole('button', { name: 'Generate verified synthesis' })
	).toBeEnabled();
	await letGo();
	await expect(main.getByText('Across interviews,')).toHaveCount(0);

	await table.getByRole('button', { name: first, exact: true }).click();
	await opened(first)
		.getByRole('button', { name: /^Synthesise across interviews/ })
		.click();
	await expect(said(first)).toBeVisible();
});

/** The Themes tab of the sample project, by the names of its button and of its navigation. */
async function themes(page: Page, collections: string, button: string) {
	const main = await openView(page, 'project');
	await main
		.getByRole('navigation', { name: collections })
		.getByRole('button', { name: button })
		.click();
	return main;
}

test('a project exported for QDA software names the documents left out', async ({ page }) => {
	const main = await themes(page, 'Collections', 'Themes');
	await main.getByRole('button', { name: 'Export', exact: true }).click();
	await main.getByRole('menuitem', { name: 'Export project (.qdpx)…' }).click();
	await expect(page.getByText('REFI-QDA project package saved.')).toBeVisible();
	const note = main.getByRole('status').filter({ hasText: 'Saved without 2 documents:' });
	await expect(note.getByRole('listitem')).toHaveText([
		'Read more than once with no reading preferred: “Carnet de terrain, 1998”. Choose one in the document first.',
		'Not read into text yet: “Registre du marché”. Read it first with New job.'
	]);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the documents left out are named in French', async ({ page }) => {
		const main = await themes(page, 'Collections', 'Thèmes');
		await main.getByRole('button', { name: 'Exporter', exact: true }).click();
		await main.getByRole('menuitem', { name: 'Exporter le projet (.qdpx)…' }).click();
		const note = main.getByRole('status').filter({ hasText: 'Enregistré sans 2 documents :' });
		await expect(note.getByRole('listitem').first()).toContainText('sans lecture retenue');
	});
});
