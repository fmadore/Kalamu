// Why a page failed when no provider said it (#451's follow-up), against the sample data
// (`?mock&failed=cut`): a page that could not be cut from its file is worded in French on the
// job's page, the library's own words after the sentence, the English sentence stored unshown.
// In the bar above it, what failed stands apart from what is done: the two colours are too close
// in lightness to touch.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('what failed stands apart from what is done in a file’s bar', async ({ page }) => {
	await openView(page, 'jobs', '&failed=cut');
	const bars = page.getByRole('main').getByRole('progressbar', { name: /^bulletin-1957-05\.pdf/ });
	await expect(bars).toHaveCount(2);
	/** Where each part of a bar starts and ends, from the bar's own start. */
	const parts = (i: number) =>
		bars.nth(i).evaluate((bar) => {
			const { left } = bar.getBoundingClientRect();
			return Array.from(bar.children, (part) => {
				const at = part.getBoundingClientRect();
				return [at.left - left, at.right - left];
			});
		});
	const whole = (await bars.first().boundingBox())!.width;
	// The first model read every page: its bar is full.
	await expect.poll(() => parts(0)).toEqual([[0, whole]]);
	// The second failed on one page of three.
	await expect.poll(async () => (await parts(1)).length).toBe(2);
	const [done, failed] = await parts(1);
	expect(failed[0] - done[1]).toBeCloseTo(2, 1);
	expect(failed[1]).toBeCloseTo(whole, 1);
	expect(failed[1] - failed[0]).toBeGreaterThan(whole / 4);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('a page not cut from its file says why in French', async ({ page }) => {
		await openView(page, 'jobs', '&failed=cut');
		const main = page.getByRole('main');
		await expect(
			main.getByText('Le PDF n’a pas pu être ouvert. (invalid cross-reference table)')
		).toBeVisible();
		await expect(main).not.toContainText('The PDF could not be opened');
	});
});
