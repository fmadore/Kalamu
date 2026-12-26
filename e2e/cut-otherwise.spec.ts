// #642: an interview of 42 minutes that two models cut otherwise, in two parts of 21 minutes and
// in three of 14, against the sample data (`?mock`). The review sets side by side only what was
// read of the same minutes, turns through the parts of the text shown, plays them, and opens the
// other model's text by itself.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('two models that cut a recording otherwise are never set side by side', async ({ page }) => {
	const main = await openView(page, 'review-cut-otherwise');
	const text = main.getByRole('region', { name: 'Reading text' });
	const strip = main.locator('footer.pages');
	const parts = strip.getByRole('button');
	const key = main.getByRole('region', { name: 'Models' });

	// The text shown is the first model's, in its own two parts; nothing is compared with it.
	await expect(text).toContainText('Premier tiers, moitié du deuxième');
	await expect(parts).toHaveCount(2);
	await expect(main.getByRole('button', { name: 'Compare' })).toHaveCount(0);
	await expect(main.getByText('The models agree')).toHaveCount(0);
	await expect(key).toContainText('gemini-transcribe-1');
	await expect(key).toContainText(
		'Cut the recording at other times: its text is not compared with this part'
	);
	// Its score says that it was counted over the whole recording.
	await expect(main).toContainText('scored over the whole document');

	// The second part starts at 21 minutes, which the other model holds in its second of three.
	await parts.nth(1).click();
	await expect(text).toContainText('La suite');
	await key.getByRole('button', { name: 'Show its text' }).click();
	await expect(parts).toHaveCount(3);
	await expect(text).toContainText('Deuxième tiers');
	await expect(strip.getByRole('button', { name: /00:14:00/ })).toHaveAttribute(
		'aria-current',
		'page'
	);
	// What plays is its own part: four seconds of the stand-in recording, not the other's six.
	await expect(main.getByText('00:14:04')).toBeVisible();

	// Marked reviewed there, no part of the first model's is.
	await main.getByRole('button', { name: 'Mark as reviewed' }).click();
	await expect(strip.getByRole('button', { name: /, reviewed/ })).toHaveCount(1);
	await key.getByRole('button', { name: 'Show its text' }).click();
	await expect(parts).toHaveCount(2);
	await expect(strip.getByRole('button', { name: /, reviewed/ })).toHaveCount(0);
	await expect(text).toContainText('Premier tiers, moitié du deuxième');
});
