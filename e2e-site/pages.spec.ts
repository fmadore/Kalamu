// Every kind of page of the website: nothing axe objects to in either theme, nothing wider than
// the smallest phone, and what the about page promises, nothing asked of another host and nothing
// kept in the browser.

import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

const PAGES = [
	'/',
	'/fr/',
	'/features/',
	'/fr/fonctions/',
	'/download/',
	'/fr/telecharger/',
	'/about/',
	'/fr/a-propos/',
	'/handwriting/',
	'/fr/manuscrits/',
	'/newspapers/',
	'/fr/journaux/',
	'/interviews/',
	'/fr/entretiens/',
	'/literature/',
	'/fr/litterature/',
	'/guide/',
	'/guide/fr/',
	'/guide/review.html',
	'/guide/fr/offline.html',
	'/guide/models.html',
	'/guide/fr/glossary.html',
	'/guide/shortcuts.html',
	'/guide/ready-made-prompts.html',
	'/guide/command-line-jobs.html',
	'/privacy.html',
	'/releases.html',
	'/formats.html',
	'/404.html'
];

for (const path of PAGES) {
	test(`${path} suits every reader`, async ({ page, context, baseURL }) => {
		const elsewhere: string[] = [];
		const errors: string[] = [];
		page.on('request', (request) => {
			const url = request.url();
			if (!url.startsWith(baseURL!) && !url.startsWith('data:')) elsewhere.push(url);
		});
		page.on('pageerror', (error) => errors.push(error.message));

		await page.emulateMedia({ reducedMotion: 'reduce' });
		await page.goto(path);
		for (const colorScheme of ['light', 'dark'] as const) {
			await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
			const { violations } = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
				.analyze();
			const found = violations.map(
				({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join('\n')}`
			);
			expect.soft(found, colorScheme).toEqual([]);
		}

		await page.setViewportSize({ width: 320, height: 640 });
		await expect
			.poll(() => page.evaluate(() => document.documentElement.scrollWidth), {
				message: 'as wide as a phone of 320 pixels'
			})
			.toBe(320);

		expect(errors).toEqual([]);
		expect(elsewhere).toEqual([]);
		expect(await context.cookies()).toEqual([]);
		expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
	});
}
