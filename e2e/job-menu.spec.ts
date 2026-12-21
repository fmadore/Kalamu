import { expect, test } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

test('a job menu names just its row, keeps the selection and returns focus after Escape', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=all-jobs');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	const rows = main.locator('tbody tr');
	for (const i of [0, 1]) await rows.nth(i).getByRole('checkbox').check();
	const toolbar = main.getByRole('toolbar', { name: '2 selected' });
	const destinations = toolbar.getByRole('combobox');
	await expect(destinations.getByRole('option')).toHaveText([
		'Add to a project…',
		'Missions in French West Africa'
	]);

	// A checked row and an unchecked one, both opened on a plain table cell.
	for (const i of [0, 2]) {
		const row = rows.nth(i);
		const more = row.getByRole('button', { name: /^Actions for “/ });
		const label = (await more.getAttribute('aria-label'))!;
		// Target the cell padding. A secondary click on a word can select it on
		// macOS, where the native Copy menu then takes precedence.
		await row
			.getByRole('cell')
			.nth(2)
			.click({ button: 'right', position: { x: 4, y: 4 } });
		const menu = page.getByRole('menu', { name: label });
		await expect(menu.getByText(label, { exact: true })).toBeVisible();
		await expect(menu.getByRole('group').getByRole('menuitem')).toHaveText([
			'Missions in French West Africa'
		]);
		await page.keyboard.press('Escape');
		await expect(more).toBeFocused();
		await expect(toolbar).toBeVisible();
		await expect(row.getByRole('checkbox')).toBeChecked({ checked: i === 0 });
	}

	const first = rows.first();
	const title = await first.getByRole('button').first().innerText();
	await first.getByRole('button', { name: /^Actions for “/ }).click();
	let question = '';
	page.once('dialog', async (dialog) => {
		question = dialog.message();
		await dialog.dismiss();
	});
	await page.getByRole('menuitem', { name: 'Delete' }).click();
	await expect.poll(() => question).toContain(`Delete “${title.trim()}”?`);
	await expect(toolbar).toBeVisible();
});

test('selected job text keeps the native Copy menu', async ({ page }) => {
	await page.goto('/?mock&idle&view=all-jobs');
	const cell = page.getByRole('main').locator('tbody tr').first().getByRole('cell').nth(2);
	const task = await cell.innerText();
	expect(task.trim()).not.toBe('');
	const result = await cell.evaluate((el) => {
		const selection = window.getSelection()!;
		selection.selectAllChildren(el);
		const allowed = el.dispatchEvent(
			new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
		);
		const selected = selection.toString();
		selection.removeAllRanges();
		return { allowed, selected };
	});
	expect(result).toEqual({ allowed: true, selected: task });
	await expect(page.getByRole('menu')).toBeHidden();
});

test('the French sidebar menu fits the minimum window and names the job', async ({ page }) => {
	await page.goto('/?mock&idle&view=new&lang=fr');
	await page.waitForLoadState('networkidle');
	const more = page
		.locator('#job-list')
		.getByRole('button', { name: /^Actions pour/ })
		.first();
	const name = (await more.getAttribute('aria-label'))!;
	await more.focus();
	await page.keyboard.press('Enter');
	const menu = page.getByRole('menu', { name });
	await expect(menu.getByText(name, { exact: true })).toBeVisible();
	await expect(
		menu.getByRole('menuitem', { name: 'Missions in French West Africa' })
	).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(more).toBeFocused();
	await page.setViewportSize({ width: 640, height: 560 });
	await page.goto('/?mock&idle&view=all-jobs&lang=fr');
	await page.waitForLoadState('networkidle');
	await page
		.getByRole('main')
		.getByRole('button', { name: /^Actions pour/ })
		.first()
		.click();
	const box = page.getByRole('menu');
	await expect(box).toBeInViewport({ ratio: 1 });
	await expect(box.getByRole('menuitem', { name: 'Supprimer' })).toBeVisible();
});
