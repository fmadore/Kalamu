import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 90_000 });

const bulletin = 'Bulletin, May 1957';
const interview = 'Interview with the imam';
const missing = 'lettre-1912-pere-eric';

async function open(page: Page, extra = '') {
	await page.goto('/?mock&idle&view=project' + extra);
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	const menu = page.getByRole('menu');
	const row = (title: string) => main.getByRole('row').filter({ hasText: title });
	const trigger = (title: string) => row(title).locator('button[aria-haspopup="menu"]');
	await expect(trigger(bulletin)).toBeVisible({ timeout: 45_000 });
	return { main, menu, row, trigger };
}

test('document menu acts on the named row alone, including after a cancelled removal', async ({
	page
}) => {
	const { main, menu, row, trigger } = await open(page);
	for (const title of [bulletin, interview]) await row(title).getByRole('checkbox').check();
	const bar = main.getByRole('toolbar', { name: '2 selected' });
	await expect(bar).toBeVisible();
	for (const accept of [false, true]) {
		await row(missing).getByRole('cell').nth(2).click({ button: 'right' });
		await expect(menu).toHaveAccessibleName(new RegExp(missing));
		await expect(menu).toContainText(missing);
		await expect(menu.getByRole('menuitem', { name: /New job/ })).toBeDisabled();
		await expect(menu.getByRole('menuitem', { name: /workflow/ })).toBeDisabled();
		let question = '';
		page.once('dialog', async (dialog) => {
			question = dialog.message();
			if (accept) await dialog.accept();
			else await dialog.dismiss();
		});
		await menu.getByRole('menuitem', { name: 'Remove from project' }).click();
		await expect.poll(() => question).toContain(missing);
		expect(question).toMatch(/file/i);
		expect(question).not.toContain(bulletin);
		await expect(menu).toBeHidden();
		await expect(row(missing)).toHaveCount(accept ? 0 : 1);
		await expect(bar).toBeVisible();
		for (const title of [bulletin, interview])
			await expect(row(title).getByRole('checkbox')).toBeChecked();
	}
	await trigger(interview).click();
	await expect(menu).toContainText(interview);
	page.once('dialog', async (dialog) => {
		await dialog.accept();
	});
	await menu.getByRole('menuitem', { name: 'Remove from project' }).click();
	await expect(row(interview)).toHaveCount(0);
	await expect(main.getByRole('toolbar', { name: '1 selected' })).toBeVisible();
	await expect(row(bulletin).getByRole('checkbox')).toBeChecked();
});

test('document menu moves focus to the next row, then to Add files after the last removal', async ({
	page
}) => {
	const { main, menu } = await open(page);
	const warnings: string[] = [];
	page.on('console', (message) => {
		if (message.text().includes('derived_inert')) warnings.push(message.text());
	});
	const triggers = main.locator('tbody button[aria-haspopup="menu"]');
	await expect(triggers).toHaveCount(4);
	for (let count = 4; count > 0; count--) {
		await triggers.first().press('Enter');
		page.once('dialog', async (dialog) => {
			await dialog.accept();
		});
		await menu.getByRole('menuitem', { name: 'Remove from project' }).press('Enter');
		await expect(triggers).toHaveCount(count - 1);
		if (count > 1) await expect(triggers.first()).toBeFocused();
	}
	await expect(main.getByRole('button', { name: 'Add files', exact: true })).toBeFocused();
	expect(warnings).toEqual([]);
});

test('document menu icons share a column across short and wrapped titles', async ({ page }) => {
	const { main } = await open(page, '&lang=fr');
	for (const width of [1280, 640, 427]) {
		await page.setViewportSize({ width, height: 800 });
		await expect
			.poll(async () => {
				const centers = await main
					.locator('tbody button[aria-haspopup="menu"] svg')
					.evaluateAll((nodes) =>
						nodes.map((node) => {
							const r = node.getBoundingClientRect();
							return r.left + r.width / 2;
						})
					);
				expect(centers).toHaveLength(4);
				return Math.max(...centers) - Math.min(...centers);
			})
			.toBeLessThanOrEqual(1);
	}
});

test('document menu leaves selected text available for native copying', async ({ page }) => {
	const { row, menu } = await open(page);
	const filename = row(bulletin).getByText('bulletin-1957-05.pdf', { exact: true });
	const result = await filename.evaluate((el) => {
		const selection = window.getSelection()!;
		selection.selectAllChildren(el);
		const allowed = el.dispatchEvent(
			new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
		);
		const selected = selection.toString();
		selection.removeAllRanges();
		return { allowed, selected };
	});
	expect(result).toEqual({ allowed: true, selected: 'bulletin-1957-05.pdf' });
	await expect(menu).toBeHidden();
});

test('document menu keyboard entry, navigation and Escape preserve the opener', async ({
	page
}) => {
	const { menu, row, trigger, main } = await open(page);
	const title = row(bulletin).getByRole('button', { name: bulletin, exact: true });
	for (const [opener, key] of [
		[title, 'Shift+F10'],
		[trigger(bulletin), 'Enter'],
		[title, 'ContextMenu']
	] as const) {
		await opener.press(key);
		await expect(menu).toContainText(bulletin);
		const items = menu.getByRole('menuitem');
		await expect(items.first()).toBeFocused();
		await page.keyboard.press('End');
		await expect(items.last()).toBeFocused();
		await page.keyboard.press('Escape');
		await expect(opener).toBeFocused();
	}
	await trigger(bulletin).click();
	await menu.getByRole('menuitem').first().click();
	await expect(main.getByRole('heading', { level: 1, name: bulletin })).toBeVisible();
});

test('document menu starts only the clicked recording and keeps the project restriction', async ({
	page
}) => {
	const { main, menu, row, trigger } = await open(page, '&kept');
	await row(bulletin).getByRole('checkbox').check();
	await trigger(interview).click();
	await menu.getByRole('menuitem', { name: /New job/ }).click();
	await expect(main).toContainText('This project is kept on this computer');
	await expect(main).toContainText('imam-2024-03.m4a');
	await expect(main).not.toContainText('bulletin-1957-05.pdf');
});

test('document menu scopes workflows and the review queue to one document', async ({ page }) => {
	for (const workflow of [true, false]) {
		const { main, menu, row, trigger } = await open(page);
		for (const title of [bulletin, interview]) await row(title).getByRole('checkbox').check();
		await trigger(bulletin).click();
		if (workflow) {
			await menu.getByRole('menuitem', { name: /workflow/ }).click();
			await expect(main).toContainText(
				'1 file · Its jobs join the project “Missions in French West Africa”.'
			);
		} else {
			await menu.getByRole('menuitem', { name: 'What to check' }).click();
			const scope = main.getByRole('combobox', { name: 'Documents', exact: true });
			await expect(scope).toHaveValue('selection');
			await expect(scope.locator('option:checked')).toHaveText('The selected document');
		}
	}
});

test('document menu stays distinct from restoring an archived project', async ({ page }) => {
	const { main, menu, trigger } = await open(page);
	const project = main.getByRole('button', { name: 'Project', exact: true });
	await project.click();
	await menu.getByRole('menuitem', { name: 'Archive', exact: true }).click();
	await expect(main).toContainText('This project is archived.');
	await trigger(interview).click();
	await expect(menu).toContainText(interview);
	await expect(menu.getByRole('menuitem', { name: 'Restore' })).toHaveCount(0);
	await page.keyboard.press('Escape');
	await project.click();
	await menu.getByRole('menuitem', { name: 'Restore', exact: true }).click();
	await expect(main).not.toContainText('This project is archived.');
	await expect(trigger(interview)).toBeVisible();
});

test('French document menu fits a small window', async ({ page }) => {
	await page.setViewportSize({ width: 427, height: 373 });
	const { menu, trigger } = await open(page, '&lang=fr');
	await trigger(bulletin).click();
	await expect(menu).toContainText(bulletin);
	await expect(menu.getByRole('menuitem', { name: 'Retirer du projet' })).toBeVisible();
	await expect(menu).toBeInViewport({ ratio: 0.99 });
	expect(await menu.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
});

test('document menu wraps a long catalogue number and keeps the last item reachable', async ({
	page
}) => {
	const { main, menu, row, trigger } = await open(page);
	const long = 'Archive-' + 'B1957'.repeat(35);
	await row(bulletin).getByRole('button', { name: bulletin, exact: true }).click();
	await main.getByRole('button', { name: 'Rename', exact: true }).click();
	const title = main.getByRole('textbox', { name: 'Title', exact: true });
	await title.fill(long);
	await title.press('Enter');
	await expect(main.getByRole('heading', { name: long })).toBeVisible();
	await main.getByRole('button', { name: 'Missions in French West Africa', exact: true }).click();
	await page.setViewportSize({ width: 427, height: 373 });
	await trigger(long).click();
	await expect(menu).toHaveAccessibleName(new RegExp(long));
	await page.keyboard.press('End');
	await expect(menu.getByRole('menuitem').last()).toBeInViewport();
	expect(await menu.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
	await page.keyboard.press('Escape');
	await expect(trigger(long)).toBeFocused();
});
