// Settings › API keys in a very wide window, as in full screen on a large display (#388): each key
// field keeps the width of the app's other key fields rather than stretching across the window.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('a key field keeps its width in a very wide window', async ({ page }) => {
	await page.setViewportSize({ width: 2560, height: 1200 });
	await openView(page, 'settings');
	const field = page.getByRole('textbox', { name: 'Google Gemini Paste the key' });
	await expect(field).toHaveCount(0);
	const change = page
		.getByRole('group', { name: 'Google Gemini' })
		.getByRole('button', { name: 'Change', exact: true });
	await change.click();
	await expect(field).toBeFocused();
	await expect(field).toBeVisible();
	const box = await field.boundingBox();
	const rem = await page.evaluate(() =>
		parseFloat(getComputedStyle(document.documentElement).fontSize)
	);
	expect(box?.width ?? Infinity).toBeLessThanOrEqual(28 * rem + 1);
	await field.fill('discarded-test-value');
	await field.press('Escape');
	await expect(change).toBeFocused();
	await change.click();
	await expect(field).toHaveValue('');
});
