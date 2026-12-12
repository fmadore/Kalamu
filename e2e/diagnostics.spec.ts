// The diagnostics file (issue #289): beside Report a problem in Settings › About, a dialog lists
// what the file holds and what it never holds before anything is saved, then says where it went.
// What goes in and how it is cut down are Rust's, tested in `crates/diagnostics`.

import { expect, test } from '@playwright/test';

test('the diagnostics file lists what it holds, then is saved where chosen', async ({ page }) => {
	await page.goto('/?mock&view=settings-about');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await expect(main.getByRole('link', { name: 'Report a problem' })).toBeVisible();
	await main.getByRole('button', { name: 'Save a diagnostics file…' }).click();

	const dialog = page.getByRole('dialog', { name: 'Save a diagnostics file' });
	await expect(dialog).toBeVisible();
	await expect(dialog).toContainText('Kalamu does not send it');
	// Each file, in the interface's words, its name in the zip and its size.
	await expect(dialog).toContainText('What each file is, in English');
	await expect(dialog).toContainText('Your settings, without the folders you chose');
	await expect(dialog).toContainText('The log of 2026-11-28');
	await expect(dialog).toContainText('logs/kalamu.log.2026-11-28, 48 KB');
	await expect(dialog).toContainText('What Kalamu wrote when it crashed');
	// Each name and its size read on one line, under the file's description (#388: the size
	// stood on a line of its own after a stray comma).
	const lines = await dialog.locator('.files li > span:nth-child(2)').evaluateAll((spans) =>
		spans.map((span) => {
			const height = span.getBoundingClientRect().height;
			const style = getComputedStyle(span);
			const line = parseFloat(style.lineHeight) || parseFloat(style.fontSize) * 1.2;
			return Math.round(height / line);
		})
	);
	expect(lines.length).toBeGreaterThan(0);
	expect(lines.every((n) => n === 1)).toBe(true);
	await expect(dialog).toContainText(
		'Never in the file: your documents or any text read from them'
	);
	await expect(dialog).toContainText('The file will take 170 KB.');

	await dialog.getByRole('button', { name: 'Save…' }).click();
	await expect(dialog).toContainText(
		'Saved to C:\\Users\\me\\Desktop\\kalamu-diagnostics.zip. Attach it to your report on GitHub.'
	);
	await expect(
		dialog.getByRole('button', { name: /^Show in (File Explorer|Finder)$/ })
	).toBeVisible();
	expect(await page.evaluate(() => window.__kalamuDiagnosticsSaved)).toBe(
		'C:\\Users\\me\\Desktop\\kalamu-diagnostics.zip'
	);
	await dialog.getByRole('button', { name: 'Close' }).click();
	await expect(dialog).toHaveCount(0);
});
