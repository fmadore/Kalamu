import { expect, test } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

test('filing two jobs, renaming one and declining deletion keeps focus in the row', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=all-jobs');
	const main = page.getByRole('main');
	const rows = main.locator('tbody tr');
	const first = rows.first();
	const checkbox = first.getByRole('checkbox');
	await checkbox.press('Space');
	await rows.nth(1).getByRole('checkbox').press('Space');
	const toolbar = main.getByRole('toolbar', { name: '2 selected' });
	const projects = toolbar.getByRole('combobox');
	await projects.focus();
	await projects.selectOption({ label: 'Missions in French West Africa' });
	await expect(toolbar).toHaveCount(0);
	await expect(checkbox).toBeFocused();
	await expect(checkbox).not.toBeChecked();
	// Jobs with the same date are ordered by name. Follow the job when it moves.
	const job = rows.filter({
		has: page.getByRole('checkbox', { name: /An-Nasr, issue 12|Field notes A8/ })
	});
	const actions = job.getByRole('button', { name: /^Actions for/ });
	for (const key of ['Escape', 'Enter']) {
		await actions.press('Enter');
		await page.getByRole('menuitem', { name: 'Rename' }).press('Enter');
		const input = job.getByRole('textbox');
		await expect(input).toBeFocused();
		await input.fill('Field notes A8');
		await input.press(key);
		await expect(job.getByText('Field notes A8', { exact: true })).toHaveCount(
			key === 'Enter' ? 1 : 0
		);
		await expect(actions).toBeFocused();
		await expect(actions).toBeInViewport();
	}
	await actions.press('Enter');
	let question = '';
	page.once('dialog', async (dialog) => {
		question = dialog.message();
		await dialog.dismiss();
	});
	await page.getByRole('menuitem', { name: 'Delete' }).press('Enter');
	await expect.poll(() => question).toContain('Delete “Field notes A8”?');
	await expect(actions).toBeFocused();
	await expect(job.getByText('Field notes A8', { exact: true })).toBeVisible();
});

test('a renamed job leaving the search results returns focus to the filter', async ({ page }) => {
	await page.goto('/?mock&idle&view=all-jobs');
	const main = page.getByRole('main');
	const search = main.locator('[data-find]');
	await search.fill('An-Nasr, issue 12');
	const row = main.locator('tbody tr').first();
	await row.getByRole('button', { name: /^Actions for/ }).press('Enter');
	await page.getByRole('menuitem', { name: 'Rename' }).press('Enter');
	const input = row.getByRole('textbox');
	await input.fill('Newspaper A8');
	await input.press('Enter');
	await expect(main.locator('tbody tr')).toHaveCount(0);
	await expect(search).toBeFocused();
});

test('renaming in either sidebar list returns to its own menu without intercepting Tab', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=jobs');
	const nav = page.getByRole('navigation', { name: 'Jobs' });
	for (const list of [nav.locator('#job-list'), nav.getByRole('region', { name: 'To resume' })]) {
		const actions = list.getByRole('button', { name: /^Actions for/ }).first();
		await actions.press('Enter');
		await page.getByRole('menuitem', { name: 'Rename' }).press('Enter');
		await list.getByRole('textbox').press('Escape');
		await expect(actions).toBeFocused();
		await actions.press('Enter');
		await page.getByRole('menuitem', { name: 'Rename' }).press('Enter');
		await list.getByRole('textbox').press('Tab');
		await expect(list.getByRole('textbox')).toHaveCount(0);
		await expect(actions).not.toBeFocused();
	}
});

test('a local interview shows destination and price together before Start', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 560 });
	await page.goto('/?mock&idle&view=new&mixed-input');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Transcribe audio/ }).click();
	await main.getByRole('button', { name: 'Add files', exact: true }).click();
	const models = main.getByRole('region', { name: /^Which model should do the work/ });
	await models.getByRole('button', { name: 'Provider', exact: true }).click();
	await models
		.getByRole('combobox', { name: 'Provider' })
		.first()
		.selectOption({ label: 'Whisper (on this computer)' });
	const summary = main.getByRole('complementary');
	await expect(summary).toContainText('1 file');
	for (const text of ['Stays on this computer', 'Nothing to pay'])
		await expect(summary.getByText(text, { exact: true }).first()).toBeInViewport();
	await expect(summary.getByRole('button', { name: /^Start/ })).toBeEnabled();
});

test('five French searches land on visible controls in a narrow dark window', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 560 });
	await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
	await page.goto('/?mock&idle&view=settings-general&lang=fr');
	const main = page.getByRole('main');
	const search = main.getByRole('combobox', { name: 'Chercher un paramètre' });
	for (const [query, target] of [
		['langue', '#settings-language'],
		['taille du texte', '#settings-reading-size'],
		['OCR', '#offline-ocr'],
		['plafond mensuel', '#spending-month-ceiling'],
		['sauvegarde', 'section[aria-labelledby="database-copies"] :focus']
	]) {
		await search.fill(query);
		await search.press('Enter');
		const destination = main.locator(target);
		await expect(destination).toBeFocused();
		await expect(destination).toBeInViewport({ ratio: 1 });
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
			640
		);
	}
});
