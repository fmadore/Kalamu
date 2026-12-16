// Settings rearranged (docs/decisions/2026-12-15-settings-rearranged.md): Storage is a tab of its
// own after General, holding the data folder, the stored answers and the safety copies; text size
// sits under Appearance and language; the servers' tab is Ollama and other servers. Seven tabs
// wrap in a narrow window rather than scroll, and the arrow keys reach each of them. Against the
// sample data (`?mock`).

import { expect, test, type Page } from '@playwright/test';

async function open(page: Page, view: string): Promise<ReturnType<Page['getByRole']>> {
	await page.goto(`/?mock&idle&view=${view}`);
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await expect(main.getByRole('tablist', { name: 'Settings sections' })).toBeVisible();
	return main;
}

/** The headings of the open tab's sections, in order. */
async function sections(page: Page): Promise<string[]> {
	return page.locator('#settings-panel h2').allInnerTexts();
}

test('Storage holds the data folder, the stored answers and the safety copies', async ({
	page
}) => {
	const main = await open(page, 'settings-storage');
	await expect(main.getByRole('tab', { name: 'Storage' })).toHaveAttribute('aria-selected', 'true');
	await expect.poll(() => sections(page)).toEqual(['Storage', 'Stored answers', 'Safety copies']);
	await expect(main.getByRole('button', { name: 'Move…' })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Clear unused results' })).toBeVisible();
	await expect(
		main.getByRole('button', { name: 'Also keep a copy in another folder…' })
	).toBeVisible();
});

test('General keeps processing, the model list, appearance and the command line, text size among it', async ({
	page
}) => {
	const main = await open(page, 'settings-general');
	await expect
		.poll(() => sections(page))
		.toEqual(['Processing', 'Models', 'Appearance and language', 'Command line']);
	await expect(main.getByRole('heading', { name: 'Text size' })).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Clear unused results' })).toHaveCount(0);
	await expect(main.getByRole('button', { name: 'Move…' })).toHaveCount(0);
	// The two sizes, after the language, in the one section.
	const look = main.locator('section', {
		has: page.getByRole('heading', { name: 'Appearance and language' })
	});
	await expect(look.getByRole('combobox', { name: 'Language of the interface' })).toBeVisible();
	await expect(look.getByRole('combobox', { name: 'Size of the interface' })).toBeVisible();
	await expect(look.getByRole('combobox', { name: 'Size of the text being read' })).toBeVisible();
});

test('the arrow keys reach every tab, Storage after General', async ({ page }) => {
	const main = await open(page, 'settings-general');
	const tabs = main.getByRole('tab');
	await expect(tabs).toHaveText([
		'API keys',
		'Offline models',
		'Ollama and other servers',
		'General',
		'Storage',
		'Spending',
		'About'
	]);
	await main.getByRole('tab', { name: 'General' }).focus();
	await page.keyboard.press('ArrowRight');
	await expect(main.getByRole('tab', { name: 'Storage' })).toBeFocused();
	await expect(main.getByRole('tab', { name: 'Storage' })).toHaveAttribute('aria-selected', 'true');
	await page.keyboard.press('ArrowLeft');
	await page.keyboard.press('ArrowLeft');
	await expect(main.getByRole('tab', { name: 'Ollama and other servers' })).toBeFocused();
	await expect(main.getByRole('heading', { name: 'Ollama and other servers' })).toBeVisible();
	await page.keyboard.press('End');
	await expect(main.getByRole('tab', { name: 'About' })).toBeFocused();
});

// The deep links into Settings: each opens its own tab.
for (const [view, tab] of [
	['settings-general', 'General'],
	['settings-storage', 'Storage'],
	['settings-servers', 'Ollama and other servers']
] as const) {
	test(`${view} opens ${tab}`, async ({ page }) => {
		const main = await open(page, view);
		await expect(main.getByRole('tab', { name: tab, exact: true })).toHaveAttribute(
			'aria-selected',
			'true'
		);
	});
}

// 640 × 560 at 150%, the smallest window at the largest size, and 900 wide at 100%: the seven
// tabs wrap onto more rows, never past the window, in English and in French.
for (const locale of ['en-US', 'fr-FR']) {
	for (const [label, viewport, scale] of [
		['640 at 150 %', { width: 427, height: 373 }, 1.5],
		['640 at 100 %', { width: 640, height: 560 }, 1],
		['900 at 100 %', { width: 900, height: 640 }, 1]
	] as const) {
		test.describe(`the tab row, ${locale}, ${label}`, () => {
			test.use({ locale, viewport, deviceScaleFactor: scale });
			test('wraps inside the window', async ({ page }) => {
				await page.goto('/?mock&idle&view=settings-storage');
				await page.waitForLoadState('networkidle');
				const row = page.getByRole('tablist');
				await expect(row.getByRole('tab')).toHaveCount(7);
				const storage = locale === 'fr-FR' ? 'Stockage' : 'Storage';
				await expect(row.getByRole('tab', { name: storage })).toBeVisible();
				const { overflow, right } = await row.evaluate((el) => ({
					overflow: el.scrollWidth - el.clientWidth,
					right: Math.max(
						...[...el.querySelectorAll('[role=tab]')].map((t) => t.getBoundingClientRect().right)
					)
				}));
				expect(overflow).toBe(0);
				expect(right).toBeLessThanOrEqual(viewport.width + 1);
			});
		});
	}
}
