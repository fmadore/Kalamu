// Spending (issue #281): Settings › Spending shows the ledger month by month, what was not
// priced counted apart, and exports it; the default ceiling is offered at Start. What is kept and
// how a ceiling pauses a job are Rust's, tested in `crates/engine` and `crates/store`.

import { expect, test } from '@playwright/test';
import { openMock, openView } from './helpers.js';

test('the monthly ceiling keeps this month’s spend when the report changes year', async ({
	page
}) => {
	await page.clock.setFixedTime(new Date(2026, 10, 15, 12));
	await page.goto('/?mock&idle&view=settings-spending');
	const main = page.getByRole('main');
	const limits = main.getByRole('region', { name: 'Limits' });
	await expect(limits).toContainText('$2.06');
	await main.getByRole('combobox', { name: 'Year' }).selectOption('2025');
	await expect(main).toContainText('$0.97 in all');
	await expect(limits).toContainText('$2.06');
});

test('Settings › Spending shows each month, by provider and project, and exports it', async ({
	page
}) => {
	await openView(page, 'settings-spending');
	const main = page.getByRole('main');
	await expect(main.getByRole('tab', { name: 'Spending' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
	await expect(main.getByRole('heading', { name: 'What was spent' })).toBeVisible();
	await expect(main.getByRole('rowheader', { name: 'November 2026' })).toBeVisible();
	await expect(main.getByRole('rowheader', { name: 'December 2025' })).toBeVisible();
	await expect(main).toContainText('$5.42 in all');
	await expect(main).toContainText('38 calls');
	await expect(main).toContainText('counted apart and never added in as nothing');
	await expect(main).toContainText('Spending before');

	// One year only.
	await main.getByRole('combobox', { name: 'Year' }).selectOption('2025');
	await expect(main.getByRole('rowheader', { name: 'November 2026' })).toHaveCount(0);
	await expect(main).toContainText('$0.97 in all');

	await main.getByRole('combobox', { name: 'Year' }).selectOption({ label: 'Every year' });
	await expect(main.getByRole('rowheader', { name: 'November 2026' })).toBeVisible();
	await main.getByText('By provider · By project').first().click();
	const providers = main.getByRole('list', { name: 'By provider' }).first();
	await expect(providers).toContainText('Mistral');
	await expect(providers).toContainText('On this computer, nothing to pay: 38 calls');
	await expect(main.getByRole('list', { name: 'By project' }).first()).toContainText(
		'Lettres de la mission'
	);

	await main.getByRole('button', { name: 'Export as a spreadsheet…' }).click();
	await expect(page.getByText('Spending exported.')).toBeVisible();
	expect(await page.evaluate(() => window.__kalamuSpendingSaved)).toMatch(/\.xlsx$/);
});

test('the default ceiling is saved and nothing spent says so', async ({ page }) => {
	await openView(page, 'settings-spending', '&spending=none');
	const main = page.getByRole('main');
	await expect(main).toContainText('Nothing spent yet.');
	await expect(main.getByRole('button', { name: 'Export as a spreadsheet…' })).toBeDisabled();
	const ceiling = main.getByRole('textbox', { name: 'Stop a job at (USD)' });
	await ceiling.fill('2,5');
	await ceiling.blur();
	await expect(ceiling).toHaveValue('2.5');
	const month = main.getByRole('textbox', { name: 'Stop all work in a month at (USD)' });
	await expect(month).toHaveValue('');
	await month.fill('40');
	await month.blur();
	await expect(month).toHaveValue('40');
	await expect(
		main.getByRole('checkbox', { name: 'Pause a job whose cost runs well past its estimate' })
	).toBeChecked();
});

test('a job paused at its ceiling resumes with a higher ceiling or none', async ({ page }) => {
	await openMock(page, 'held=ceiling');
	await page
		.getByRole('button', { name: /^Rapports de cercle, Dori/ })
		.first()
		.click();
	const main = page.getByRole('main');
	await expect(main).toContainText('which reached its ceiling of $0.40');
	// The notice says it now, not the line under what it spent.
	await expect(main).not.toContainText('Pauses at $0.40, its ceiling');
	const ceiling = main.getByRole('textbox', { name: 'New ceiling (USD)' });
	const resume = main.getByRole('button', { name: 'Resume with this ceiling' });
	await expect(resume).toBeDisabled();
	await ceiling.fill('0.3');
	await expect(main).toContainText('Set a ceiling above $0.42');
	await expect(resume).toBeDisabled();
	await ceiling.fill('1');
	await expect(resume).toBeEnabled();
	await expect(main.getByRole('button', { name: 'Resume without a ceiling' })).toBeVisible();
});

test('a job paused at the monthly ceiling resumes once it is raised or removed', async ({
	page
}) => {
	await openMock(page, 'held=month');
	await page
		.getByRole('button', { name: /^Rapports de cercle, Dori/ })
		.first()
		.click();
	const main = page.getByRole('main');
	await expect(main).toContainText('your work has cost $20.35 this month');
	await expect(main).toContainText('monthly ceiling of $20.00');
	const ceiling = main.getByRole('textbox', { name: 'New monthly ceiling (USD)' });
	const resume = main.getByRole('button', { name: 'Resume with this monthly ceiling' });
	await expect(resume).toBeDisabled();
	await ceiling.fill('20');
	await expect(main).toContainText('Set a monthly ceiling above $20.35');
	await expect(resume).toBeDisabled();
	await ceiling.fill('40');
	await expect(resume).toBeEnabled();
	await expect(
		main.getByRole('button', { name: 'Resume without a monthly ceiling' })
	).toBeVisible();
});

test('a month’s ceiling reached with other jobs’ batches says so', async ({ page }) => {
	await openMock(page, 'held=batches');
	await page
		.getByRole('button', { name: /^Rapports de cercle, Dori/ })
		.first()
		.click();
	const main = page.getByRole('main');
	await expect(main).toContainText('your work has cost $12.50 this month');
	await expect(main).toContainText('are estimated at $7.80');
	const ceiling = main.getByRole('textbox', { name: 'New monthly ceiling (USD)' });
	const resume = main.getByRole('button', { name: 'Resume with this monthly ceiling' });
	await ceiling.fill('20');
	await expect(main).toContainText('Set a monthly ceiling above $20.30');
	await expect(resume).toBeDisabled();
	await ceiling.fill('30');
	await expect(resume).toBeEnabled();
});

test('a job’s page shows its ceiling under what it has spent before it is reached', async ({
	page
}) => {
	await openMock(page);
	await page
		.getByRole('button', { name: /^Rapports de cercle, Dori/ })
		.first()
		.click();
	const main = page.getByRole('main');
	await expect(main.getByRole('definition').filter({ hasText: '$0.006' })).toBeVisible();
	await expect(main.getByText('Pauses at $0.40, its ceiling')).toBeVisible();
	// A job with no ceiling says nothing of one.
	await page
		.getByRole('button', { name: /^Bulletin, May 1957/ })
		.first()
		.click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bulletin, May 1957');
	await expect(main).not.toContainText('its ceiling');
});

test('a job paused past its estimate says so', async ({ page }) => {
	await openMock(page, 'held=estimate');
	await page
		.getByRole('button', { name: /^Rapports de cercle, Dori/ })
		.first()
		.click();
	await expect(page.getByRole('main')).toContainText('well past its estimate of $0.002');
});

test('New job offers the default ceiling at Start', async ({ page }) => {
	await openMock(page, 'ceiling&view=new');
	await expect(page.getByRole('textbox', { name: 'Stop at (USD)' })).toHaveValue('5');
});

test('changing the display currency converts amounts and ceiling labels across screens', async ({
	page
}) => {
	await openView(page, 'settings-spending');
	const main = page.getByRole('main');
	const picker = main.getByRole('combobox', { name: 'Display currency' });
	await expect(picker).toHaveValue('USD');
	await expect(main).toContainText('$5.42 in all');

	await picker.selectOption('EUR');
	await expect(main.getByRole('combobox', { name: 'Display currency' })).toHaveValue('EUR');
	await expect(main).toContainText('€5.06 in all');
	await expect(main).toContainText('Approximate conversion from US dollars');
	await expect(main.getByRole('textbox', { name: 'Stop a job at (EUR)' })).toBeVisible();
	await expect(
		main.getByRole('textbox', { name: 'Stop all work in a month at (EUR)' })
	).toBeVisible();

	// New job reflects the chosen display currency too.
	await page.getByRole('button', { name: 'New job' }).click();
	await expect(page.getByRole('textbox', { name: 'Stop at (EUR)' })).toBeVisible();
});
