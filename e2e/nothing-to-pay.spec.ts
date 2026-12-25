// A model on this computer has nothing to pay, and each screen that prices work says so in words
// rather than as about $0.000 (#412): a dictionary's proposed merges, the steps of a workflow, and
// the rest of a sample. New job, the interviews and the screening are in their own specs.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

const zero = /\$0\.000/;

test('proposed merges say it for a model on this computer, and a price for another', async ({
	page
}) => {
	const main = await openView(page, 'project');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	const merges = main.getByRole('region', { name: 'Proposed merges' });
	await merges.getByRole('button', { name: 'Ask a model to propose merges' }).click();
	const model = merges.getByRole('combobox', { name: 'Model' });

	await merges.getByRole('combobox', { name: 'Provider' }).selectOption('gemini');
	await expect(merges.getByText(/^About \$/)).toBeVisible();

	await merges.getByRole('combobox', { name: 'Provider' }).selectOption('local-llm');
	await expect(model).not.toHaveValue('');
	await expect(merges.getByText('Nothing to pay, on this computer.')).toBeVisible();
	await expect(merges).not.toContainText(zero);
});

test('a workflow’s step on this computer says it, beside a step that is priced', async ({
	page
}) => {
	const main = await openView(page, 'jobs', '&unplaced');
	await main.getByRole('button', { name: 'Read and correct, keeping positions' }).click();
	await main.getByRole('button', { name: 'Save', exact: true }).click();
	const run = main.getByRole('region', { name: 'Run this workflow' });
	await expect(run.getByRole('listitem').first()).toContainText(
		'stays on this computer · nothing to pay'
	);
	await expect(run).not.toContainText(zero);
});

/** Has the engine answer that the rest of the sample runs on this computer, for nothing. */
async function restIsHere(page: Page): Promise<void> {
	await page.evaluate(() => {
		const { __TAURI_INTERNALS__: shell } = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
		};
		const { invoke } = shell;
		shell.invoke = async (cmd, args) => {
			const answer = await invoke(cmd, args);
			if (cmd !== 'rest_estimate') return answer;
			const { estimate, ...rest } = answer as { estimate: { rows: object[] } };
			const rows = estimate.rows.map((row) => ({
				...row,
				nothing_to_pay: true,
				estimate: { usd: 0, economy_usd: null }
			}));
			return { ...rest, estimate: { rows, total_usd: 0, total_economy_usd: 0 } };
		};
	});
}

test('the rest of a sample says it, and not that the pages already read cost nothing', async ({
	page
}) => {
	const main = await openView(page, 'new', '&sample');
	await restIsHere(page);
	await page
		.getByRole('button', { name: /Bulletin, January 1958/ })
		.first()
		.click();
	await expect(
		main.getByText('37 pages left, nothing to pay, on this computer.', { exact: true })
	).toBeVisible();
	await expect(main).not.toContainText(zero);
	await expect(main.getByText(/already read cost nothing/)).toHaveCount(0);
});
