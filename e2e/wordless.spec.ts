// Minutes of a transcript without a word (#687), against the sample data (`?mock&silent`): the
// review says when in the recording, until the part is marked reviewed, and the list of what to
// check says it too.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

const WHEN = 'No words from 00:22:02 to 00:25:10';
const NOTE = `${WHEN}. The recording may be silent there, or the model left out what is said: listen to check.`;

test('the review says when a transcript has no words, until the part is reviewed', async ({
	page
}) => {
	const main = await openView(page, 'review-audio', '&silent');
	await expect(main.getByRole('button', { name: 'Next', exact: true })).toBeVisible();
	await expect(main.getByRole('note')).toHaveCount(0);
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(main.getByRole('note')).toHaveText(NOTE);
	await main.getByRole('button', { name: /^Mark as reviewed/ }).click();
	await expect(main.getByRole('note')).toHaveCount(0);
});

test('the list of what to check says it, and opens the part', async ({ page }) => {
	const main = await openView(page, 'queue', '&silent');
	const reason = main.getByRole('checkbox', { name: /^Minutes without words/ });
	await expect(reason).toBeChecked();
	await expect(main.getByText(WHEN)).toBeVisible();
	await reason.uncheck();
	await expect(main.getByText(WHEN)).toHaveCount(0);
	await reason.check();

	const part = main.getByRole('listitem').filter({ hasText: WHEN });
	await part.getByRole('button', { name: /in the review$/ }).click();
	await expect(main.getByRole('note')).toHaveText(NOTE);
});
