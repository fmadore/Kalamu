import { expect, test } from '@playwright/test';

test('project menus fit a narrow window and return focus without running an action', async ({
	page
}) => {
	await page.setViewportSize({ width: 427, height: 373 });
	await page.goto('/?mock&idle&view=project&lang=fr');
	const main = page.getByRole('main');
	const project = main.getByRole('button', { name: 'Projet', exact: true });
	await project.press('ArrowDown');
	const menu = page.getByRole('menu', { name: /Actions du projet/ });
	await expect(menu.getByRole('menuitem')).toHaveCount(7);
	await expect(menu.getByRole('menuitem', { name: 'Modifier' })).toBeFocused();
	await page.keyboard.press('End');
	await expect(menu.getByRole('menuitem', { name: 'Supprimer le projet' })).toBeFocused();
	await expect(menu).toBeInViewport({ ratio: 0.99 });
	expect(await menu.evaluate((el) => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
	await page.keyboard.press('Escape');
	await expect(project).toBeFocused();
	await expect(main.getByRole('button', { name: 'Ajouter des fichiers' })).toBeVisible();
	const add = main.getByRole('button', { name: 'Ajouter', exact: true });
	await add.press('Enter');
	await expect(page.getByRole('menuitem')).toHaveCount(5);
	await page.keyboard.press('ArrowDown');
	await expect(page.getByRole('menuitem', { name: /nouveaux fichiers/ })).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(add).toBeFocused();
});
