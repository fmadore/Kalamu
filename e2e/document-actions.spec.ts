import { expect, test } from '@playwright/test';

test('document actions keep a first selection in reach and return focus from Organise', async ({
	page
}) => {
	await page.setViewportSize({ width: 640, height: 560 });
	await page.goto('/?mock&idle&view=project');
	const main = page.getByRole('main');
	const row = main.getByRole('row').filter({ hasText: 'Bulletin, May 1957' });
	const check = row.getByRole('checkbox');
	await check.check();
	await expect(check).toBeInViewport();
	await expect(row).toBeInViewport({ ratio: 0.95 });
	const bar = main.getByRole('toolbar', { name: '1 selected' });
	await expect(bar.getByRole('button', { name: 'New job with these' })).toBeVisible();
	await expect(bar.getByRole('button', { name: 'Run a workflow' })).toBeVisible();
	const organize = bar.getByRole('button', { name: 'Organise', exact: true });
	await organize.press('Enter');
	const panel = page.getByRole('dialog');
	await expect(panel.getByLabel('Add a tag')).toBeVisible();
	await expect(panel.getByLabel('Add to a collection…')).toBeVisible();
	await expect(panel).toBeInViewport({ ratio: 0.99 });
	await page.keyboard.press('Escape');
	await expect(organize).toBeFocused();
	await expect(check).toBeChecked();
});

test('French document actions fit one line beside each other at 640 pixels', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 560 });
	await page.goto('/?mock&idle&view=project&lang=fr');
	const main = page.getByRole('main');
	const first = main.getByRole('row').filter({ hasText: 'Bulletin, May 1957' });
	await first.getByRole('checkbox').check();
	const bar = main.getByRole('toolbar');
	const start = bar.getByRole('button', { name: 'Nouveau traitement avec ceux-ci' });
	const more = bar.getByRole('button', { name: 'Plus', exact: true });
	await expect(more).toBeVisible();
	await page.evaluate(() => document.fonts.ready);
	await expect(first).toBeInViewport({ ratio: 0.95 });
	expect(Math.abs((await start.boundingBox())!.y - (await more.boundingBox())!.y)).toBeLessThan(2);
});

test('document actions apply to the visible selection and clearing filters restores the table', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=project');
	const main = page.getByRole('main');
	const search = main.getByRole('textbox', { name: 'Find a document' });
	const all = main.getByRole('checkbox', { name: 'Select all documents shown' });
	await all.check();
	await expect(main.getByRole('toolbar', { name: '4 selected' })).toBeVisible();
	await search.fill('Bulletin, May 1957');
	const bar = main.getByRole('toolbar', { name: '1 selected' });
	const more = bar.getByRole('button', { name: 'More', exact: true });
	await more.press('Enter');
	await page.keyboard.press('End');
	await expect(page.getByRole('menuitem', { name: 'Remove from project' })).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(more).toBeFocused();
	// A hidden tick must never enlarge the scope of a destructive action.
	await more.press('Enter');
	const confirmation = page.waitForEvent('dialog');
	const removing = page.getByRole('menuitem', { name: 'Remove from project' }).click();
	const prompt = await confirmation;
	const question = prompt.message();
	await prompt.dismiss();
	await removing;
	expect(question).toContain('Remove this document from the project?');
	await expect(bar).toBeVisible();
	await main.getByRole('button', { name: 'Clear filters', exact: true }).click();
	await expect(search).toHaveValue('');
	await expect(main.getByRole('toolbar', { name: '4 selected' })).toBeVisible();
});

test('More opens again when pressed as soon as its menu has closed', async ({ page }) => {
	await page.goto('/?mock&idle&view=project');
	const main = page.getByRole('main');
	await main.getByRole('checkbox', { name: 'Select all documents shown' }).check();
	const more = main
		.getByRole('toolbar', { name: '4 selected' })
		.getByRole('button', { name: 'More', exact: true });
	await more.press('Enter');
	const menu = page.getByRole('menu');
	await expect(menu).toBeVisible();
	// Closed and pressed in one go: the menu is told that it closed only after the press.
	await more.evaluate((button: HTMLElement) => {
		document.querySelector<HTMLElement>('[role="menu"]:popover-open')!.hidePopover();
		button.click();
	});
	await expect(menu.getByRole('menuitem').first()).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(menu).toHaveCount(0);
	await expect(more).toBeFocused();
});
