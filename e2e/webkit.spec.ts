// Each main screen opens without an error, in English and in French, in WebKit and Chromium;
// in WebKit on a Mac, shortcuts are written as on a Mac and the player plays the formats the
// engine sends it on macOS (`Playback::WEBKIT` in crates/media); and the menus opened in the
// top layer are as tall as what they hold.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

const VIEWS = [
	'',
	'new',
	'jobs',
	'jobs-analysis',
	'jobs-decision',
	'jobs-references',
	'all-jobs',
	'settings',
	'glossary',
	'prompts-analysis',
	'review',
	'review-audio',
	'review-analysis',
	'review-contents',
	'review-records',
	'review-references',
	'review-correction',
	'projects',
	'document',
	'queue',
	'search',
	'map',
	'timeline',
	'models',
	'workflow',
	'run'
];

/** Errors the page throws or logs while it opens. */
function collectErrors(page: Page): string[] {
	const errors: string[] = [];
	page.on('pageerror', (e) => errors.push(e.message));
	page.on('console', (msg) => {
		if (msg.type() === 'error') errors.push(msg.text());
	});
	return errors;
}

for (const view of VIEWS) {
	test(`the ${view || 'start'} screen opens without an error`, async ({ page }) => {
		const errors = collectErrors(page);
		await page.goto(`/?mock${view ? `&view=${view}` : ''}`);
		await page.waitForLoadState('networkidle');
		await expect(page.locator('main, [role="main"]').first()).toBeVisible();
		expect(errors).toEqual([]);
	});
}

// The same screens on a system set to French, which the interface follows by default.
test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });
	for (const view of VIEWS) {
		test(`the ${view || 'start'} screen opens in French without an error`, async ({ page }) => {
			const errors = collectErrors(page);
			await page.goto(`/?mock${view ? `&view=${view}` : ''}`);
			await page.waitForLoadState('networkidle');
			await expect(page.locator('html')).toHaveAttribute('lang', 'fr');
			await expect(page.getByRole('navigation', { name: 'Traitements' })).toBeVisible();
			await expect(page.locator('main, [role="main"]').first()).toBeVisible();
			expect(errors).toEqual([]);
		});
	}
});

// The same screens on a system set to German, which the interface follows by default.
test.describe('in German', () => {
	test.use({ locale: 'de-DE' });
	for (const view of VIEWS) {
		test(`the ${view || 'start'} screen opens in German without an error`, async ({ page }) => {
			const errors = collectErrors(page);
			await page.goto(`/?mock${view ? `&view=${view}` : ''}`);
			await page.waitForLoadState('networkidle');
			await expect(page.locator('html')).toHaveAttribute('lang', 'de');
			await expect(page.getByRole('navigation', { name: 'Aufträge' })).toBeVisible();
			await expect(page.locator('main, [role="main"]').first()).toBeVisible();
			expect(errors).toEqual([]);
		});
	}
});

test('shortcuts are written with ⌘ on a Mac', async ({ page }) => {
	test.skip(process.platform !== 'darwin', 'WebKit reports a Mac only on macOS');
	await page.goto('/?mock');
	await expect(page.locator('.kbd').first()).toHaveText('⌘N');
});

test('the player plays every format the engine gives it on macOS', async ({ page }) => {
	test.skip(process.platform !== 'darwin', 'the codecs are the system’s, so only a Mac tells');
	await page.goto('/?mock');
	const support = await page.evaluate(() => {
		const audio = document.createElement('audio');
		const types = {
			// Played as is.
			mp3: 'audio/mpeg',
			m4a: 'audio/mp4',
			aac: 'audio/aac',
			wav: 'audio/wav',
			flac: 'audio/flac',
			mp4: 'video/mp4'
		};
		return Object.fromEntries(
			Object.entries(types).map(([name, type]) => [name, audio.canPlayType(type)])
		);
	});
	for (const [name, answer] of Object.entries(support)) {
		expect(answer, `${name} plays in WebKit`).not.toBe('');
	}
});

/**
 * Fails when a menu opened in the top layer is taller than what it holds, or its rows are
 * stretched: WebKit on macOS drew ContextMenu's menus from their top to the window's bottom,
 * a Rename row a third of the window tall (#378).
 */
async function expectContentHeight(menu: Locator): Promise<void> {
	await expect(menu).toBeVisible();
	const size = await menu.evaluate((box) => {
		const outer = box.getBoundingClientRect();
		const padding = parseFloat(getComputedStyle(box).paddingBottom);
		const shown = [...box.children].filter((c) => c.getClientRects().length > 0);
		const last = shown[shown.length - 1]?.getBoundingClientRect();
		const controls = [...box.querySelectorAll('button, input')].map(
			(c) => c.getBoundingClientRect().height
		);
		return {
			height: outer.height,
			window: innerHeight,
			// What is left under the last row, above the padding.
			below: last ? outer.bottom - last.bottom - padding : 0,
			tallest: Math.max(0, ...controls)
		};
	});
	expect(size.below, 'no empty space under the last row').toBeLessThanOrEqual(2);
	expect(size.tallest, 'no row stretched').toBeLessThan(48);
	expect(size.height).toBeLessThan(size.window / 2);
}

test.describe('menus are their content’s height', () => {
	test.describe.configure({ timeout: 60_000 });

	test('a job’s menu', async ({ page }) => {
		await openView(page, 'all-jobs');
		const more = page
			.getByRole('main')
			.getByRole('button', { name: /^Actions for “/ })
			.first();
		const name = (await more.getAttribute('aria-label')) ?? '';
		await more.click();
		const menu = page.getByRole('menu', { name, exact: true });
		await expect(menu).not.toContainText('Loading…');
		await expectContentHeight(menu);
	});

	test('a name’s menu in an analysis, and its Rename box', async ({ page }) => {
		await openView(page, 'review-analysis');
		const dakar = page
			.getByRole('main')
			.getByRole('region', { name: 'Answers' })
			.locator('[data-field="places"]')
			.getByRole('button', { name: 'Dakar', exact: true });
		await dakar.click();
		const menu = page.getByRole('menu', { name: 'What to do with “Dakar”' });
		await expectContentHeight(menu);
		await menu.getByRole('menuitem', { name: 'Rename' }).click();
		const field = page.getByRole('textbox', { name: 'Rename' });
		await expect(field).toBeFocused();
		await expectContentHeight(page.getByRole('dialog').filter({ has: field }));
	});

	test('the passage menu', async ({ page }) => {
		await openView(page, 'review');
		const text = page.getByRole('main').getByRole('region', { name: 'Reading text' });
		await expect(text).toContainText('deux cents fidèles', { timeout: 30_000 });
		await page.locator('.page').first().focus();
		await page.evaluate(() => {
			const line = [...document.querySelectorAll('.text.numbered .line .t')].find((l) =>
				l.textContent?.includes('deux cents fidèles')
			);
			if (!line) throw new Error('no line');
			const range = document.createRange();
			range.selectNodeContents(line);
			getSelection()?.removeAllRanges();
			getSelection()?.addRange(range);
		});
		await page.keyboard.press('Shift+F10');
		await expectContentHeight(
			page.getByRole('menu', { name: 'What to do with the selected text' })
		);
	});
});

// WebKit, as Safari on a Mac, does not focus a button that is clicked: a dialog or menu it
// opened found nothing focused to give the focus back to, and left it at the window's top
// (#53's last point). The control pressed is now its opener in every engine.
test.describe('the focus goes back to the button clicked', () => {
	test('a dialog', async ({ page }) => {
		await openView(page, 'settings-about');
		const open = page.getByRole('main').getByRole('button', { name: 'Save a diagnostics file…' });
		await open.click();
		const dialog = page.getByRole('dialog', { name: 'Save a diagnostics file' });
		await dialog.getByRole('button', { name: 'Cancel' }).click();
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect(open).toBeFocused();
	});

	test('a job’s menu', async ({ page }) => {
		await openView(page, 'all-jobs');
		const more = page
			.getByRole('main')
			.getByRole('button', { name: /^Actions for “/ })
			.first();
		const name = (await more.getAttribute('aria-label')) ?? '';
		await more.click();
		await expect(page.getByRole('menu', { name, exact: true })).toBeVisible();
		await page.keyboard.press('Escape');
		await expect(page.getByRole('menu')).toHaveCount(0);
		await expect(more).toBeFocused();
	});
});
