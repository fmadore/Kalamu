// Add from a digital library (IIIF) (#286), against the sample data's library
// (src/lib/dev/mockLibrary.ts), in both engines: a refusal said in a sentence that wraps inside
// the dialog, at the usual size and at 150% from the smallest window, rather than run out of
// sight; and Stop pressed while the pages are fetched, which ends the fetch with the pages
// already kept and adds no document until the researcher asks (rc1's H16 and H17). That the
// crate stops asking pages waiting their turn is Rust's, tested in
// `crates/iiif/src/volume/tests.rs`.

import { expect, test, type Page } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

async function openDialog(page: Page) {
	await page.goto('/?mock&view=new');
	await page.waitForLoadState('networkidle');
	await page
		.getByRole('main')
		.getByRole('button', { name: 'Add from a digital library (IIIF)' })
		.click();
	return page.getByRole('dialog', { name: 'Add from a digital library (IIIF)' });
}

/** What scrolls sideways in the dialog, by its tag and class: nothing when everything wraps. A
 * field's own text scrolls inside it, as it should. */
const sideways = (page: Page) =>
	page.evaluate(() =>
		[...document.querySelectorAll('[role=dialog], [role=dialog] *')]
			.filter((el) => el.tagName !== 'INPUT' && el.scrollWidth - el.clientWidth > 0)
			.map((el) => `${el.tagName}.${el.className}: ${el.scrollWidth - el.clientWidth}`)
	);

for (const [name, size] of [
	['at the usual size', { viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 }],
	[
		'at 150% from the smallest window',
		{ viewport: { width: 427, height: 373 }, deviceScaleFactor: 1.5 }
	]
] as const) {
	test.describe(name, () => {
		test.use(size);
		test('a library’s refusal and the local address’s wrap inside the dialog', async ({ page }) => {
			const dialog = await openDialog(page);
			const address = dialog.getByRole('textbox', { name: 'Manifest address' });
			for (const [at, said] of [
				[
					'https://refused.example.org/iiif/manifest.json',
					// The sentence, then only the status, once.
					/^The library refused the request\. The volume may be restricted, or need a sign-in Kalamu does not do\. \(HTTP 403\)$/
				],
				['https://localhost/manifest.json', /^Kalamu asks only addresses on the internet/]
			] as const) {
				await address.fill(at);
				await dialog.getByRole('button', { name: 'Read the address' }).click();
				const alert = dialog.getByRole('alert');
				await expect(alert).toHaveText(said);
				expect(await sideways(page)).toEqual([]);
				const box = await alert.boundingBox();
				const frame = await dialog.boundingBox();
				expect(box && frame && box.x + box.width <= frame.x + frame.width + 1).toBe(true);
			}
		});
	});
}

test('Stop ends the fetch with the pages kept, and adds no document until asked', async ({
	page
}) => {
	const dialog = await openDialog(page);
	await dialog
		.getByRole('textbox', { name: 'Manifest address' })
		.fill('https://iiif.example.org/register/manifest.json');
	await dialog.getByRole('button', { name: 'Read the address' }).click();
	await dialog.getByRole('button', { name: 'Fetch 6 pages' }).click();
	const stop = dialog.getByRole('button', { name: 'Stop' });
	await stop.click();
	await expect(
		dialog.getByText(
			'Stopped. The pages already fetched are kept: fetch again to go on from where it stopped.'
		)
	).toBeVisible();
	// Still open, nothing added: the page kept is offered, and fetching again goes on.
	await expect(dialog).toBeVisible();
	await expect(dialog.getByRole('button', { name: 'Add the page fetched' })).toBeVisible();
	await expect(dialog.getByRole('button', { name: 'Fetch again' })).toBeVisible();
	await expect(page.getByRole('main').getByText('Pages of one document')).toHaveCount(0);
});
