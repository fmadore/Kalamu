import { expect, test } from '@playwright/test';

test('All jobs stays pinned and a stopped job has one row with its own menu', async ({ page }) => {
	await page.goto('/?mock&idle&view=jobs');
	const sidebar = page.getByRole('navigation', { name: 'Jobs' });
	const all = sidebar.getByRole('button', { name: /^All jobs \(\d+\)/ });
	await expect(all).toBeInViewport();
	const list = sidebar.locator('#job-list');
	const y = (await all.boundingBox())!.y;
	await list.evaluate((el) => (el.scrollTop = el.scrollHeight));
	expect(await list.evaluate((el) => el.scrollTop)).toBeGreaterThan(0);
	expect((await all.boundingBox())!.y).toBe(y);
	const foot = sidebar.getByRole('region', { name: 'To resume' });
	const stopped = sidebar.getByRole('button', { name: /^Rapports de cercle, Dori/ });
	await expect(stopped).toHaveCount(1);
	await foot.getByRole('button', { name: '1 more' }).click();
	await expect(sidebar.getByRole('button', { name: /^Entretiens Ouagadougou/ })).toHaveCount(1);
	const menu = foot.getByRole('button', { name: 'Actions for “Rapports de cercle, Dori”' });
	await menu.press('Enter');
	await expect(page.getByRole('menu')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(menu).toBeFocused();
	await all.click();
	await expect(page.getByRole('heading', { name: 'All jobs', level: 1 })).toBeVisible();
});

test('the run waiting for review precedes the examples', async ({ page }) => {
	await page.goto('/?mock&idle&view=workflows');
	const main = page.getByRole('main');
	const waiting = main.getByRole('button', { name: /Bulletin, June 1957/ });
	await expect(waiting).toContainText('For you to check');
	await expect(waiting).toContainText('1 cut off');
	await expect(waiting).toBeInViewport();
	expect((await waiting.boundingBox())!.y).toBeLessThan(
		(await main.locator('#workflow-examples').boundingBox())!.y
	);
	await main
		.getByText('How prompts, saved pipelines and workflows differ', { exact: true })
		.click();
	await expect(main.getByText(/folder of scanned letters/)).toBeVisible();
	await waiting.click();
	await expect(main.getByText('Bulletin, June 1957', { exact: true }).first()).toBeVisible();
});

test('narrow French examples give long step names room beside the icon', async ({ page }) => {
	await page.setViewportSize({ width: 427, height: 520 });
	await page.goto('/?mock&idle&view=workflows&lang=fr');
	const diagram = page.getByRole('figure').filter({ hasText: 'Personnes, lieux et organisations' });
	const caption = diagram.getByText('Personnes, lieux et organisations', { exact: true });
	await expect(caption).toBeVisible();
	const tile = diagram.locator('.is-step .tile').last();
	const icon = (await tile.boundingBox())!;
	expect((await caption.boundingBox())!.x).toBeGreaterThan(icon.x + icon.width);
	expect(await diagram.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
});

test('one model notice identifies both steps and each replacement is independent', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=workflow');
	const main = page.getByRole('main');
	const notice = main.getByText(/replaces .*This set-up keeps/);
	await expect(notice).toHaveCount(1);
	await expect(notice).toContainText('Step 1 · Step 2');
	const choices = main.getByRole('button', { name: /^Use .* · Step/ });
	await expect(choices).toHaveCount(2);
	await choices.first().click();
	await expect(choices).toHaveCount(1);
	await expect(choices).toHaveAccessibleName(/Step 2/);
	await expect(notice).not.toContainText('Step 1');
	await choices.click();
	await expect(notice).toHaveCount(0);
});

for (const view of ['glossary', 'settings-about', 'new']) {
	test(`keyboard help from ${view} brings the shortcuts into focus`, async ({ page }) => {
		await page.goto('/?mock&idle&view=' + view);
		const main = page.getByRole('main');
		if (view === 'new')
			await main.getByRole('button', { name: /What is meant by “Pipeline”/ }).click();
		if (view === 'glossary') await main.getByRole('searchbox').fill('model');
		const link = main.getByRole('button', { name: 'Keyboard', exact: true });
		await link.press('Enter');
		const section = main.getByRole('region', { name: 'Keyboard' });
		await expect(section).toBeFocused();
		await expect(section.getByRole('heading', { name: 'Keyboard', exact: true })).toBeInViewport();
		if (view === 'glossary') await expect(main.getByRole('searchbox')).toHaveValue('model');
	});
}

test('job completion and the waiting review are both visible in the heading', async ({ page }) => {
	await page.goto('/?mock&idle&view=jobs');
	const heading = page.getByRole('main').locator('header').first();
	await expect(heading).toContainText('Done');
	await expect(heading).toContainText('For you to check');
});
