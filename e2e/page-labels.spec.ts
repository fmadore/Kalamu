// A page's own label (#52): typed beside its file in New job's order, the pages after it
// numbered from it, sent with the job and shown with the page in the review. Against the sample
// folder of photographs (`src/lib/dev/mockPages.ts`: IMG_10, IMG_2, IMG_1 and IMG_3), whose job
// the sample data keeps and reviews (`src/lib/dev/mockLabelled.ts`).

import { expect, test } from '@playwright/test';
import type { NewJob } from '../src/lib/bindings/NewJob.js';

test('a label typed for a page goes with the job and names the page in the review', async ({
	page
}) => {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Add a folder' }).click();
	await expect(main.getByRole('button', { name: 'Remove IMG_10.jpg' })).toBeVisible();
	await main.getByRole('radio', { name: /^Pages of one document/ }).check();
	const order = main.getByRole('list', { name: 'Order of the pages' });
	await expect(order.getByRole('listitem')).toHaveCount(4);

	// Typed for the first page, then the pages after it numbered from it.
	const first = order.getByRole('textbox', { name: 'Label of page 1 (IMG_1.jpg)' });
	await first.fill('f. 12v');
	await order
		.getByRole('button', { name: 'Number the pages after IMG_1.jpg from its label' })
		.click();
	await expect(page.getByText('3 pages labelled.')).toBeVisible();
	await expect(order.getByRole('textbox', { name: 'Label of page 2 (IMG_2.jpg)' })).toHaveValue(
		'f. 13r'
	);
	await expect(order.getByRole('textbox', { name: 'Label of page 4 (IMG_10.jpg)' })).toHaveValue(
		'f. 14r'
	);
	// The last page left without one keeps its number.
	await order.getByRole('textbox', { name: 'Label of page 4 (IMG_10.jpg)' }).fill('');

	// A page moved keeps its label.
	await order.getByRole('button', { name: 'Move IMG_3.jpg up' }).click();
	await expect(order.getByRole('textbox', { name: 'Label of page 2 (IMG_3.jpg)' })).toHaveValue(
		'f. 13v'
	);

	page.on('dialog', (d) => void d.accept());
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect.poll(() => page.evaluate(() => window.__kalamuJobAsked !== undefined)).toBe(true);
	const job = (await page.evaluate(() => window.__kalamuJobAsked)) as NewJob;
	expect(job.sources).toHaveLength(1);
	expect(job.sources[0].pages?.map((p) => [p.file_name, p.label ?? ''])).toEqual([
		['IMG_1.jpg', 'f. 12v'],
		['IMG_3.jpg', 'f. 13v'],
		['IMG_2.jpg', 'f. 13r'],
		['IMG_10.jpg', '']
	]);

	// The job's page: its document reviewed, each page named by its number and its label.
	await main.getByRole('button', { name: 'Review', exact: true }).first().click();
	const shown = page.getByRole('combobox', { name: 'Review' });
	await expect(shown.locator('option:checked')).toHaveText('Page 1 · f. 12v');
	await page.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(shown.locator('option:checked')).toHaveText('Page 2 · f. 13v');
	// The page left without a label keeps its number alone.
	await expect(shown.locator('option').nth(3)).toHaveText('Page 4');
});
