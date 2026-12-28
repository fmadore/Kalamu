import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 90_000 });

async function open(page: Page, view = 'review', width = 640, height = 560) {
	await page.setViewportSize({ width, height });
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await page.goto(`/?mock&idle&view=${view}`);
	await page.waitForLoadState('networkidle');
	await expect(page.locator('.review h1')).toBeVisible({ timeout: 30000 });
	await page.evaluate(() => document.fonts.ready);
}

test('the French result is readable on arrival, with separate page and workflow actions', async ({
	page
}) => {
	await open(page, 'review&lang=fr');
	const main = page.getByRole('main');
	const views = main.getByRole('group', { name: 'Disposition de la relecture' });
	await expect(views.getByRole('button', { name: 'Texte' })).toHaveAttribute(
		'aria-pressed',
		'true'
	);
	const reading = main.getByRole('region', { name: 'Texte lu' }).locator('.page');
	await expect(reading).toBeInViewport({ ratio: 0.99 });
	expect(await reading.evaluate((el) => el.clientHeight)).toBeGreaterThanOrEqual(120);
	await expect(main.getByRole('button', { name: /^Relu\b/, pressed: true })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Continuer', exact: true })).toBeVisible();
	const summary = main.locator('summary').filter({ hasText: 'Étape 1 sur 2' });
	await summary.click();
	await expect(main.getByText(/Quand vous aurez vérifié/)).toBeVisible();
	await summary.click();
	await views.getByRole('button', { name: 'Source' }).click();
	const scan = main.locator('.desk.scan');
	const zoom = main.locator('.zoom');
	await expect(scan).toBeInViewport({ ratio: 0.99 });
	expect((await scan.boundingBox())!.height).toBeGreaterThan(150);
	expect(await scan.evaluate((el) => el.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
		(await zoom.boundingBox())!.y + 1
	);
	await views.getByRole('button', { name: 'Vue partagée' }).click();
	await expect(reading).toBeVisible();
	await expect(scan).toBeVisible();
	await expect(summary).toBeVisible();
});

test('a correction draft, text position and scan zoom survive switching and resizing', async ({
	page
}) => {
	await open(page);
	const main = page.getByRole('main');
	const views = main.getByRole('group', { name: 'Review layout' });
	const source = views.getByRole('button', { name: 'Source' });
	const text = views.getByRole('button', { name: 'Text', exact: true });
	await source.click();
	await main.getByRole('button', { name: 'Zoom in', exact: true }).click();
	await expect(main.locator('.zoom-value')).toContainText('125');
	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const editor = main.getByRole('textbox', { name: /^Correct / });
	await expect(editor).toBeFocused();
	const draft = 'A correction in progress.\n'.repeat(48);
	await editor.fill(draft);
	const pane = main.locator('.text .page');
	await pane.evaluate((el) => (el.scrollTop = 180));
	await source.click();
	await expect(editor).toBeHidden();
	await expect(main.locator('.zoom-value')).toContainText('125');
	await text.focus();
	await page.keyboard.press('Enter');
	await expect(editor).toHaveValue(draft);
	expect(await pane.evaluate((el) => el.scrollTop)).toBeGreaterThan(100);
	await page.setViewportSize({ width: 1280, height: 800 });
	await expect(views).toBeHidden({ timeout: 15000 });
	await expect(main.locator('.desk.scan')).toBeVisible();
	await expect(editor).toHaveValue(draft);
	await page.setViewportSize({ width: 640, height: 560 });
	await expect(text).toHaveAttribute('aria-pressed', 'true');
	await expect(editor).toHaveValue(draft);
});

test('a laptop review fits two panes without changing the saved sidebar preference', async ({
	page
}) => {
	await open(page, 'review', 900, 640);
	const main = page.getByRole('main');
	const scan = main.locator('.desk.scan');
	const text = main.locator('.text .page');
	await expect(scan).toBeInViewport();
	await expect(text).toBeInViewport();
	expect((await text.boundingBox())!.x).toBeGreaterThan((await scan.boundingBox())!.x + 250);
	await expect(page.getByRole('button', { name: 'Show the job list' })).toBeVisible();
	await page.setViewportSize({ width: 1280, height: 800 });
	await expect(page.getByRole('button', { name: 'Hide the job list' })).toBeVisible();
});

test('a comparison is reachable from either pane and can be closed', async ({ page }) => {
	await open(page);
	const main = page.getByRole('main');
	const views = main.getByRole('group', { name: 'Review layout' });
	await main.getByRole('button', { name: 'Compare', exact: true }).click();
	const compared = views.getByRole('button', { name: 'Text compared' });
	await expect(compared).toHaveAttribute('aria-pressed', 'true');
	await views.getByRole('button', { name: 'Text', exact: true }).click();
	await expect(main.locator('.third')).toBeHidden();
	await compared.click();
	await main.locator('.close-compare').click();
	await expect(compared).toHaveCount(0);
	await expect(main.locator('.text .page')).toBeVisible();
});

test('switching back to the transcript keeps the same audio player and position', async ({
	page,
	browserName
}) => {
	await open(page, 'review-audio');
	const views = page.getByRole('group', { name: 'Review layout' });
	const source = views.getByRole('button', { name: 'Source' });
	await source.click();
	const audio = page.locator('main audio');
	const original = await audio.elementHandle();
	// Windows Playwright WebKit can leave the WAV at HAVE_NOTHING. Still check that
	// switching panes keeps the exact player on systems without a decoder.
	const seekable =
		!(browserName === 'webkit' && process.platform === 'win32') &&
		(await audio.evaluate((el: HTMLAudioElement) => !!el.canPlayType('audio/wav')));
	if (seekable) {
		await expect
			.poll(() => audio.evaluate((el: HTMLAudioElement) => el.readyState))
			.toBeGreaterThan(0);
		await audio.evaluate((el: HTMLAudioElement) => (el.currentTime = 4));
	}
	await views.getByRole('button', { name: 'Text', exact: true }).click();
	await source.click();
	expect(await audio.evaluate((el, before) => el === before, original)).toBe(true);
	if (seekable)
		expect(await audio.evaluate((el: HTMLAudioElement) => el.currentTime)).toBeCloseTo(4, 1);
});

test('all folded navigation icons share a centre line in the top bar and side rail', async ({
	page
}) => {
	await open(page, 'review&lang=fr');
	const nav = page.getByRole('navigation', { name: 'Traitements' });
	for (const width of [640, 427, 900]) {
		await page.setViewportSize({ width, height: 560 });
		await expect
			.poll(async () => {
				const icons = await nav.locator('button:visible svg, a:visible svg').evaluateAll((nodes) =>
					nodes.map((node) => {
						const rect = node.getBoundingClientRect();
						return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 };
					})
				);
				expect(icons.length).toBeGreaterThanOrEqual(8);
				const centers = icons.map((icon) => (width > 760 ? icon.x : icon.y));
				return Math.max(...centers) - Math.min(...centers);
			})
			.toBeLessThanOrEqual(1);
	}
});

test('the difference shortcut reveals the result when the source has the whole pane', async ({
	page
}) => {
	await open(page);
	const views = page.getByRole('group', { name: 'Review layout' });
	await views.getByRole('button', { name: 'Source' }).click();
	await page.keyboard.press('f');
	await expect(views.getByRole('button', { name: 'Text', exact: true })).toHaveAttribute(
		'aria-pressed',
		'true'
	);
	await expect(page.locator('.readings')).toBeVisible();
});

test('a compared page marked reviewed keeps its differences, not worked out again', async ({
	page
}) => {
	await open(page, 'review', 1280, 800);
	const main = page.getByRole('main');
	const places = main.locator('.page [data-entry]');
	await expect(places.first()).toBeVisible();
	const shown = await places.count();
	// The app's own calls, counted from here on (#584).
	await page.evaluate(() => {
		const w = window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown) => Promise<unknown> };
			__compared: number;
		};
		w.__compared = 0;
		const { invoke } = w.__TAURI_INTERNALS__;
		w.__TAURI_INTERNALS__.invoke = (cmd, args) => {
			if (cmd === 'diff_texts') w.__compared++;
			return invoke(cmd, args);
		};
	});
	const compared = () =>
		page.evaluate(() => (window as unknown as { __compared: number }).__compared);

	const mark = main.getByRole('button', { name: /^(Mark as reviewed|Reviewed)\s*(Ctrl|⌘)/ });
	const was = await mark.getAttribute('aria-pressed');
	for (const now of [was === 'true' ? 'false' : 'true', was!]) {
		await mark.click();
		await expect(mark).toHaveAttribute('aria-pressed', now);
		await expect(places).toHaveCount(shown);
	}
	await page.waitForLoadState('networkidle');
	expect(await compared()).toBe(0);

	// A correction changes the text, and is compared.
	await main.getByRole('button', { name: 'Correct', exact: true }).first().click();
	const editor = main.getByRole('textbox', { name: /^Correct / });
	await editor.fill(`${await editor.inputValue()} Revu.`);
	await main.getByRole('button', { name: /^Save correction/ }).click();
	await expect.poll(compared).toBeGreaterThan(0);
});
