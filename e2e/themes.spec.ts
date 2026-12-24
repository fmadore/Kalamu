// A theme synthesised across interviews, against the sample data (`?mock`), in both engines: a
// synthesis that arrives once another theme is open stays with the theme it was made for, which
// shows it when it is opened again.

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
