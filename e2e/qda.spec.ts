// An interview analysis written for qualitative analysis software (#285): its job's page offers
// a REFI-QDA project, saved where the researcher chooses. What the file holds is Rust's, tested
// in `crates/export` (against the standard's schema) and `crates/engine`.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('an interview analysis’s page saves it as a REFI-QDA project', async ({ page }) => {
	await openView(page, 'jobs-interview');
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'For NVivo, MAXQDA or ATLAS.ti' })).toBeVisible();
	await main.getByRole('button', { name: 'Export as a REFI-QDA project…' }).click();
	await expect(page.getByText('REFI-QDA project saved.')).toBeVisible();
	const asked = await page.evaluate(
		() => (window as unknown as { __kalamuQda?: Record<string, string> }).__kalamuQda
	);
	expect(asked?.path).toMatch(/\.qdpx$/);
	expect(asked?.jobId).toBe('00000000-0000-0000-0000-0000000000i1');
});

test('a job that quotes nothing offers no REFI-QDA project', async ({ page }) => {
	await openView(page, 'jobs-analysis');
	await expect(page.getByRole('main').getByRole('heading', { level: 1 })).toBeVisible();
	await expect(
		page.getByRole('main').getByRole('heading', { name: 'For NVivo, MAXQDA or ATLAS.ti' })
	).toHaveCount(0);
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the button is named in French', async ({ page }) => {
		await openView(page, 'jobs-interview');
		await expect(
			page.getByRole('main').getByRole('button', { name: 'Exporter comme projet REFI-QDA…' })
		).toBeVisible();
	});
});
