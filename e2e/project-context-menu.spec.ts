import { expect, test } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

test('sidebar and Projects home context menus rename, archive, restore, save and delete projects', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=projects');
	await page.waitForLoadState('networkidle');

	const main = page.getByRole('main');
	const sidebarList = page.locator('#project-list');

	// Show archived projects on Projects home and restore the archived one via Shift+F10.
	await main.getByRole('checkbox', { name: /Show archived projects/ }).check();
	const archivedRow = main.locator('button.project', { hasText: 'Ouagadougou interviews 2024' });
	await archivedRow.focus();
	await page.keyboard.press('Shift+F10');
	const archivedMenu = page.getByRole('menu', {
		name: 'Project actions for “Ouagadougou interviews 2024”'
	});
	await expect(archivedMenu.getByRole('menuitem', { name: 'Restore' })).toBeVisible();
	await archivedMenu.getByRole('menuitem', { name: 'Restore' }).click();

	// Restoring refreshes both lists: both projects now appear in the sidebar.
	await expect(
		sidebarList.locator('button.project', { hasText: 'Ouagadougou interviews 2024' })
	).toBeVisible();

	// Right-click a project in the sidebar, verify items, and Escape back to it.
	const sidebarProject = sidebarList.locator('button.project', {
		hasText: 'Missions in French West Africa'
	});
	await sidebarProject.click({ button: 'right' });
	const sidebarMenu = page.getByRole('menu', {
		name: 'Project actions for “Missions in French West Africa”'
	});
	await expect(sidebarMenu.getByRole('menuitem')).toHaveText([
		'Rename',
		'Archive',
		'Save to a file…',
		'Delete project'
	]);
	await page.keyboard.press('Escape');
	await expect(sidebarProject).toBeFocused();

	// Open the ⋯ button on the sidebar project and rename it inline; both lists update.
	const sidebarMore = sidebarList.getByRole('button', {
		name: 'Project actions for “Missions in French West Africa”'
	});
	await sidebarMore.click();
	await page.getByRole('menuitem', { name: 'Rename' }).click();
	const renameInput = sidebarList.getByRole('textbox', { name: 'Project name' });
	await expect(renameInput).toBeFocused();
	await renameInput.fill('Missions AOF 1950');
	await page.keyboard.press('Enter');

	await expect(
		sidebarList.locator('button.project', { hasText: 'Missions AOF 1950' })
	).toBeVisible();
	await expect(main.locator('button.project', { hasText: 'Missions AOF 1950' })).toBeVisible();
	await expect(
		sidebarList.getByRole('button', { name: 'Project actions for “Missions AOF 1950”' })
	).toBeFocused();

	// Escape cancels an inline rename on Projects home without changing the name.
	const homeMore = main.getByRole('button', { name: 'Project actions for “Missions AOF 1950”' });
	await homeMore.click();
	await page.getByRole('menuitem', { name: 'Rename' }).click();
	const homeRename = main.getByRole('textbox', { name: 'Project name' });
	await expect(homeRename).toBeFocused();
	await homeRename.fill('Should not save');
	await page.keyboard.press('Escape');
	await expect(main.locator('button.project', { hasText: 'Missions AOF 1950' })).toBeVisible();
	await expect(homeMore).toBeFocused();

	// Save to a file… opens the project-file dialog and returns focus on Escape.
	await homeMore.click();
	await page.getByRole('menuitem', { name: 'Save to a file…' }).click();
	const saveDialog = page.getByRole('dialog', { name: 'Save this project to a file' });
	await expect(saveDialog.getByRole('button', { name: 'Save…' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(saveDialog).toBeHidden();
	await expect(homeMore).toBeFocused();

	// Open the project workspace, then rename it from the sidebar and confirm the heading syncs.
	await sidebarList.locator('button.project', { hasText: 'Missions AOF 1950' }).click();
	await expect(main.getByRole('heading', { level: 1, name: 'Missions AOF 1950' })).toBeVisible();
	await sidebarList
		.getByRole('button', { name: 'Project actions for “Missions AOF 1950”' })
		.click();
	await page.getByRole('menuitem', { name: 'Rename' }).click();
	const liveRename = sidebarList.getByRole('textbox', { name: 'Project name' });
	await liveRename.fill('Missions AOF');
	await page.keyboard.press('Enter');
	await expect(main.getByRole('heading', { level: 1, name: 'Missions AOF' })).toBeVisible();

	// Archiving the currently open project from the sidebar navigates cleanly to Projects home.
	await sidebarList.getByRole('button', { name: 'Project actions for “Missions AOF”' }).click();
	await page.getByRole('menuitem', { name: 'Archive' }).click();
	await expect(main.getByRole('heading', { level: 1, name: 'Projects' })).toBeVisible();
	await expect(sidebarList.locator('button.project', { hasText: 'Missions AOF' })).toHaveCount(0);

	// Open the second project and delete it from the sidebar (confirming dialog).
	await sidebarList.locator('button.project', { hasText: 'Ouagadougou interviews 2024' }).click();
	await expect(
		main.getByRole('heading', { level: 1, name: 'Ouagadougou interviews 2024' })
	).toBeVisible();
	let confirmText = '';
	page.once('dialog', async (dialog) => {
		confirmText = dialog.message();
		await dialog.accept();
	});
	await sidebarList
		.getByRole('button', { name: 'Project actions for “Ouagadougou interviews 2024”' })
		.click();
	await page.getByRole('menuitem', { name: 'Delete project' }).click();
	await expect
		.poll(() => confirmText)
		.toContain('Delete the project “Ouagadougou interviews 2024”?');
	await expect(main.getByRole('heading', { level: 1, name: 'Projects' })).toBeVisible();
	await expect(
		main.locator('button.project', { hasText: 'Ouagadougou interviews 2024' })
	).toHaveCount(0);
});

test('sidebar drag-and-drop still adds a finished job to a project alongside its menu button', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=new');
	await page.waitForLoadState('networkidle');

	const job = page
		.locator('#job-list section[aria-labelledby="group-finished"] button.job')
		.first();
	const project = page.locator('#project-list button.project').first();
	await job.scrollIntoViewIfNeeded();
	await project.scrollIntoViewIfNeeded();
	const from = (await job.boundingBox())!;
	const to = (await project.boundingBox())!;

	await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
	await page.mouse.down();
	await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 10 });
	await expect(page.getByText('Drop on a project to add the job to it')).toBeVisible();
	await page.mouse.up();
	await expect(page.getByRole('status').filter({ hasText: /Added to the project/ })).toBeVisible();
});

test('French project context menus use translated labels on sidebar and Projects home', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=projects&lang=fr');
	await page.waitForLoadState('networkidle');

	const sidebarMore = page
		.locator('#project-list')
		.getByRole('button', { name: /^Actions du projet/ })
		.first();
	await sidebarMore.click();
	const menu = page.getByRole('menu', { name: /^Actions du projet/ });
	await expect(menu.getByRole('menuitem')).toHaveText([
		'Renommer',
		'Archiver',
		'Enregistrer dans un fichier…',
		'Supprimer le projet'
	]);
	await page.keyboard.press('Escape');

	const main = page.getByRole('main');
	await main.getByRole('checkbox', { name: /Afficher les projets archivés/ }).check();
	await main
		.getByRole('button', { name: 'Actions du projet «\u00a0Ouagadougou interviews 2024\u00a0»' })
		.click();
	await expect(page.getByRole('menuitem', { name: 'Restaurer' })).toBeVisible();
});
