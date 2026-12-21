import { expect, test } from '@playwright/test';

test('a missing unread original has no misleading review shortcut', async ({ page }) => {
	await page.goto('/?mock&idle&view=project');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'lettre-1912-pere-eric', exact: true }).click();
	const bar = main.getByRole('region', { name: 'Review', exact: true });
	await expect(bar).toContainText('The original is missing');
	await expect(bar.getByRole('button')).toHaveCount(0);
});

test('queue filters recover a failed item and open the right job', async ({ page }) => {
	await page.goto('/?mock&idle&view=queue');
	const main = page.getByRole('main');
	const failed = main.getByRole('checkbox', { name: /^Failed/ });
	const job = main.getByRole('button', { name: 'Open job Entretiens Ouagadougou' });
	await expect(job).toBeVisible();
	await failed.uncheck();
	await expect(job).toBeHidden();
	await main.getByRole('button', { name: 'Reset filters', exact: true }).press('Enter');
	await expect(failed).toBeFocused();
	await expect(failed).toBeChecked();
	await job.press('Enter');
	await expect(
		main.getByRole('heading', { level: 1, name: 'Entretiens Ouagadougou' })
	).toBeVisible();
});

test('the document shortcut opens its preferred text without changing the choice', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=document');
	const main = page.getByRole('main');
	const bar = main.getByRole('region', { name: 'Review', exact: true });
	await bar.getByRole('button', { name: /Open review.*claude-opus/ }).press('Enter');
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText('trois cents');
	await main.getByRole('button', { name: 'Back', exact: true }).click();
	await bar.getByRole('button', { name: /All results/ }).click();
	await expect(main.getByRole('heading', { name: 'Results', exact: true })).toBeFocused();
	const results = main.getByRole('region', { name: 'Results', exact: true });
	await results.getByRole('button', { name: 'Preferred', exact: true }).click();
	const choose = bar.getByRole('button', { name: 'Choose a reading' });
	await choose.press('Enter');
	await page.getByRole('menuitem', { name: /Extract text.*gemini-3/ }).press('Enter');
	await expect(main.getByRole('region', { name: 'Reading text' })).toContainText('deux cents');
	await main.getByRole('button', { name: 'Back', exact: true }).click();
	await expect(choose).toBeVisible();
	await expect(results.getByRole('button', { name: 'Preferred', exact: true })).toHaveCount(0);
});

test('resetting filters keeps the words and collection, including mixed scripts', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=project&arabic');
	const main = page.getByRole('main');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Search' })
		.click();
	const query = main.getByRole('searchbox', { name: 'Words to find' });
	const scope = main.getByRole('combobox', { name: 'Documents', exact: true });
	await scope.selectOption({ label: 'Bulletins' });
	await query.fill('pèlerinage OR السوق');
	const toggle = main.getByRole('button', { name: /^Filters/ });
	await expect(toggle).toHaveAttribute('aria-expanded', 'false');
	await toggle.click();
	await main
		.getByRole('combobox', { name: 'Results of' })
		.selectOption({ label: 'Translate a text' });
	await toggle.click();
	await expect(main.getByRole('list', { name: 'Active filters' })).toContainText(
		'Translate a text'
	);
	await expect(main.getByText('Not found in the text searched.')).toBeVisible();
	await main.getByRole('button', { name: 'Reset filters', exact: true }).first().press('Enter');
	await expect(toggle).toBeFocused();
	await expect(scope.locator('option:checked')).toHaveText('Bulletins');
	await expect(query).toHaveValue('pèlerinage OR السوق');
	await expect(main.locator('mark')).toHaveText(['pèlerinage', 'السوق']);
	await query.clear();
	await expect(main.locator('mark')).toHaveCount(0);
	await expect(main.getByText('Search the text read in this project')).toBeVisible();
});
