// #287: the size of the interface and of the text being read, remembered on this computer; every
// screen checked by axe in both themes, at the largest size from the smallest window, and in a
// contrast theme (forced colours). Against the sample data (`?mock`), in both engines, except
// forced colours, which only Chromium emulates (and only Windows has).
//
// The interface's size is the webview's zoom (docs/decisions/2026-11-28-text-size.md): at 150%,
// a window of 640 × 560, the smallest Kalamu opens, lays its screens out as a page of 427 × 373
// does, which is what these tests give the browser.

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { openView, primary } from './helpers.js';

test.describe.configure({ timeout: 90_000 });

/** Every screen, as the preview opens it. */
const SCREENS = [
	'new',
	'jobs',
	'jobs-analysis',
	'jobs-decision',
	'jobs-references',
	'all-jobs',
	'review',
	'review-audio',
	'review-analysis',
	'review-analysis-scan',
	'review-contents',
	'review-interview',
	'review-records',
	'review-references',
	'review-correction',
	'settings',
	'settings-general',
	'settings-storage',
	'settings-about',
	'glossary',
	'prompts',
	'projects',
	'project',
	'document',
	'queue',
	'search',
	'map',
	'timeline',
	'models',
	'workflows',
	'workflow',
	'run'
];

/**
 * What axe reports that is left as it is, each with why. Rules are WCAG 2.2 A and AA.
 * - `label-content-name-mismatch` on a row of the list of what to check: the row is one button
 *   whose name says what it does ("Open Bulletin, May 1957, Page 1, in the review"), holding
 *   the words a voice user would say (the document and the place); its other words (the
 *   reasons, the note, the set-up, the job, the date) are its description, said after its name.
 */
const EXCEPTIONS: { rule: string; target: RegExp; why: string }[] = [
	{
		rule: 'label-content-name-mismatch',
		target: /^button\[aria-describedby="\S+-why /,
		why: 'the row is named for what it does; its document and place are in the name'
	}
];

async function open(page: Page, view: string, extra = ''): Promise<void> {
	// The diagrams' steps fade in one after the other: axe would read a step half faded as
	// too pale. Reduced motion draws them at rest at once.
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await openView(page, view, extra);
	await expect(page.getByRole('main')).toBeVisible();
	// Animations (How it works, the readings) settled, so axe reads the screen at rest.
	await page.waitForTimeout(400);
}

/** The violations axe finds on the page, less the exceptions written down above. */
async function violations(page: Page, forced = false): Promise<string[]> {
	const axe = new AxeBuilder({ page }).withTags([
		'wcag2a',
		'wcag2aa',
		'wcag21a',
		'wcag21aa',
		'wcag22aa'
	]);
	// In a contrast theme the colours are the theme's, which the researcher chose, not Kalamu's:
	// axe's contrast reads Chromium's emulation of one, with a disabled button's dimming.
	if (forced) axe.disableRules(['color-contrast']);
	const result = await axe.analyze();
	return result.violations.flatMap((v) =>
		v.nodes
			.filter((n) => {
				const target = n.target.join(' ');
				return !EXCEPTIONS.some((e) => e.rule === v.id && e.target.test(target));
			})
			.map((n) => `${v.id}: ${n.target.join(' ')} (${v.help})`)
	);
}

for (const scheme of ['light', 'dark'] as const) {
	test.describe(`axe, ${scheme} theme`, () => {
		test.use({ colorScheme: scheme });
		for (const view of SCREENS) {
			test(`${view} has no accessibility violations`, async ({ page }) => {
				await open(page, view);
				await expect(page.locator('html')).toHaveAttribute('data-theme', scheme);
				expect(await violations(page)).toEqual([]);
			});
		}
	});
}

test.describe('at the largest size, from the smallest window', () => {
	// 640 × 560 at 150%.
	test.use({ viewport: { width: 427, height: 373 }, deviceScaleFactor: 1.5 });
	for (const view of SCREENS) {
		test(`${view} fits the window`, async ({ page }) => {
			await open(page, view);
			// Nothing scrolls sideways: neither the page nor the work area.
			const sideways = await page.evaluate(() =>
				[document.documentElement, document.querySelector('main')].map((el) =>
					el ? el.scrollWidth - el.clientWidth : 0
				)
			);
			expect(sideways).toEqual([0, 0]);
			// Every button of the masthead is inside the window, the primary one included.
			const width = page.viewportSize()?.width ?? 0;
			for (const button of await page.locator('main .masthead button:visible').all()) {
				const box = await button.boundingBox();
				expect(box, await button.innerText()).not.toBeNull();
				expect(box!.x + box!.width).toBeLessThanOrEqual(width + 1);
			}
		});
	}

	test('Export descriptions modal fits the smallest window at 150%', async ({ page }) => {
		await open(page, 'project');
		await page.getByRole('button', { name: 'Project', exact: true }).click();
		await page.getByRole('menuitem', { name: 'Export descriptions' }).click();
		const dialog = page.getByRole('dialog', { name: 'Export descriptions' });
		await expect(dialog).toBeVisible();
		const width = page.viewportSize()?.width ?? 0;
		const box = await dialog.boundingBox();
		expect(box).not.toBeNull();
		expect(box!.x).toBeGreaterThanOrEqual(0);
		expect(box!.x + box!.width).toBeLessThanOrEqual(width + 1);
		const select = dialog.getByRole('combobox').first();
		const sBox = await select.boundingBox();
		expect(sBox).not.toBeNull();
		expect(sBox!.x + sBox!.width).toBeLessThanOrEqual(width + 1);
	});
});

/** How much of a scan's pane shows the page above its zoom bar, once the pane is scrolled into
 * view, and whether the whole review had to scroll for it. */
async function scanRoom(page: Page): Promise<{ above: number; reviewScrolls: boolean }> {
	const source = page.getByRole('main').getByRole('region', { name: 'Source' });
	await source.scrollIntoViewIfNeeded();
	return source.evaluate((pane) => {
		const desk = pane.querySelector('.desk.scan')?.getBoundingClientRect();
		const zoom = pane.querySelector('.zoom')?.getBoundingClientRect();
		const review = pane.closest('.review');
		if (!desk || !zoom || !review) throw new Error('no scan, zoom bar or review');
		return {
			above: zoom.top - desk.top,
			reviewScrolls: review.scrollHeight > review.clientHeight + 1
		};
	});
}

// #388 (G1 of the Mac test day): at 640 pt wide and 150 %, the stacked review gave the scan a
// strip of about 60 pt, mostly under its zoom bar. The scan keeps room for the page above the
// zoom bar however small the window, a bar of its own wrapping onto two lines included, and a
// window of usual height keeps its page strip in view.
for (const [label, viewport, scale, view] of [
	['640 × 560 at 150 %', { width: 427, height: 373 }, 1.5, 'review'],
	[
		'640 × 560 at 150 %, a scan bar on two lines',
		{ width: 427, height: 373 },
		1.5,
		'review-correction'
	],
	['640 × 840 at 150 %', { width: 427, height: 560 }, 1.5, 'review'],
	['640 × 560 at 100 %', { width: 640, height: 560 }, 1, 'review'],
	['960 × 640 at 100 %', { width: 960, height: 640 }, 1, 'review'],
	['1280 × 720 at 100 %', { width: 1280, height: 720 }, 1, 'review']
] as const) {
	test.describe(`the review of a scan at ${label}`, () => {
		test.use({ viewport, deviceScaleFactor: scale });
		test(`${view} keeps room for the page above the zoom bar`, async ({ page }) => {
			await open(page, view);
			// A narrow review now starts on the result. Exercise the same stacked layout
			// as before, including its minimum space for the scan at enlarged text sizes.
			const split = page.getByRole('button', { name: 'Split view', exact: true });
			if (await split.isVisible()) await split.click();
			const room = await scanRoom(page);
			expect(room.above).toBeGreaterThanOrEqual(90);
			if (viewport.height >= 640) expect(room.reviewScrolls).toBe(false);
		});
	});
}

test('the size of the interface is changed from the keyboard and remembered', async ({ page }) => {
	await open(page, 'settings-general');
	const size = page.getByRole('combobox', { name: 'Size of the interface' });
	await expect(size).toHaveValue('1');
	const mod = await primary(page);
	// Elsewhere than in the review of a scan, Ctrl (⌘) + makes it larger, and says so.
	await page.getByRole('heading', { name: 'Appearance and language' }).click();
	await page.keyboard.press(`${mod}+Equal`);
	await expect(size).toHaveValue('1.1');
	await expect(page.getByText('Interface size: 110%')).toBeVisible();
	await page.keyboard.press(`${mod}+Equal`);
	await page.keyboard.press(`${mod}+Equal`);
	await page.keyboard.press(`${mod}+Equal`);
	await expect(size).toHaveValue('1.5');
	await expect(page.getByText('Interface size: 150%, the largest')).toBeVisible();
	await page.keyboard.press(`${mod}+Minus`);
	await expect(size).toHaveValue('1.25');

	// Kept between launches.
	await page.reload();
	await page.waitForLoadState('networkidle');
	await expect(page.getByRole('combobox', { name: 'Size of the interface' })).toHaveValue('1.25');
	await page.keyboard.press(`${mod}+Digit0`);
	await expect(page.getByRole('combobox', { name: 'Size of the interface' })).toHaveValue('1');
});

test('in the review of a scan, Ctrl + zooms the scan and leaves the interface', async ({
	page
}) => {
	await open(page, 'review');
	const main = page.getByRole('main');
	const shown = main.locator('.zoom-value');
	const before = await shown.innerText();
	await page.keyboard.press(`${await primary(page)}+Equal`);
	await expect(shown).not.toHaveText(before);
	expect(await page.evaluate(() => localStorage.getItem('kalamu.size.interface'))).toBeNull();
});

test('the text being read has a size of its own, remembered', async ({ page }) => {
	await open(page, 'review');
	const text = page.getByRole('main').getByRole('region', { name: 'Reading text' });
	const sizeOf = () =>
		text
			.locator('.text')
			.first()
			.evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
	const usual = await sizeOf();

	await open(page, 'settings-general');
	const reading = page.getByRole('combobox', { name: 'Size of the text being read' });
	await reading.selectOption({ label: '150%' });
	await open(page, 'review');
	expect(await sizeOf()).toBeCloseTo(usual * 1.5, 0);
	await open(page, 'settings-general');
	await expect(reading).toHaveValue('1.5');
});

test.describe('in a contrast theme (forced colours)', () => {
	test.use({ forcedColors: 'active', colorScheme: 'dark' });
	test.skip(({ browserName }) => browserName !== 'chromium', 'only Chromium emulates them');

	test('the differences, their legend and the chips keep a mark of their own', async ({ page }) => {
		await open(page, 'review');
		const main = page.getByRole('main');
		const text = main.getByRole('region', { name: 'Reading text' });
		// A difference keeps a filled mark in the theme's highlight, unlike the words around it.
		const mark = text.locator('.mark.marked').first();
		const ground = await mark.evaluate((el) => getComputedStyle(el).backgroundColor);
		const around = await text
			.locator('.text')
			.first()
			.evaluate((el) => getComputedStyle(el).backgroundColor);
		expect(ground).not.toBe(around);
		expect(ground).not.toBe('rgba(0, 0, 0, 0)');
		// The legend's yellow key keeps a fill and an edge.
		const key = main.locator('.key.marker');
		expect(await key.evaluate((el) => getComputedStyle(el).outlineStyle)).toBe('solid');
		// The current page and the current job: an inner ring.
		const current = page.locator('[aria-current="page"]').first();
		expect(await current.evaluate((el) => getComputedStyle(el).outlineStyle)).toBe('solid');

		// A chip keeps its edge; its dot is drawn.
		await open(page, 'queue');
		const chip = page.getByRole('main').locator('.chip.warn, .chip.danger, .chip.ok').first();
		expect(await chip.evaluate((el) => getComputedStyle(el).borderTopWidth)).toBe('1px');
		const dot = await chip.evaluate((el) => getComputedStyle(el, '::before').backgroundColor);
		expect(dot).not.toBe('rgba(0, 0, 0, 0)');
	});

	for (const view of SCREENS) {
		test(`${view} has no accessibility violations`, async ({ page }) => {
			await open(page, view);
			expect(await violations(page, true)).toEqual([]);
		});
	}
});
