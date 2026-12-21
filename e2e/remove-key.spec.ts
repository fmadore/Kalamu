// Removing a provider's key in Settings › API keys asks first (rc2's test pass: one click deleted
// it, with no question and no undo). The question names the provider and the place the system
// keeps keys, as `src/lib/platform.ts` names it for the system the page takes itself to run on;
// Cancel keeps the key, Remove deletes it. Against the sample data (`?mock`), in both engines,
// where the system's dialog is the browser's.

import { expect, test, type Dialog, type Page } from '@playwright/test';
import { onMac, openView } from './helpers.js';

/** Clicks Remove on a provider's key, answering the question with `agree`; gives the question. */
async function remove(page: Page, provider: string, agree: boolean): Promise<string> {
	const asked = new Promise<string>((resolve) => {
		page.once('dialog', (dialog: Dialog) => {
			resolve(dialog.message());
			void (agree ? dialog.accept() : dialog.dismiss());
		});
	});
	const row = page.getByRole('main').locator('.key').filter({ hasText: provider });
	await row.getByRole('button', { name: 'Remove', exact: true }).click();
	return asked;
}

test('removing a key asks first: Cancel keeps it, Remove deletes it', async ({ page }) => {
	await openView(page, 'settings');
	const row = page.getByRole('main').locator('.key').filter({ hasText: 'Google Gemini' });
	await expect(row.getByText('Saved', { exact: true })).toBeVisible();
	const mac = await onMac(page);
	const keychain = mac ? 'the macOS Keychain' : 'Windows Credential Manager';

	const question = await remove(page, 'Google Gemini', false);
	expect(question).toBe(
		`Remove the Google Gemini key? The key saved in ${keychain} is deleted. To use Google Gemini again, you will need to paste a key.`
	);
	await expect(row.getByText('Saved', { exact: true })).toBeVisible();
	await expect(row.getByRole('button', { name: 'Remove', exact: true })).toBeEnabled();

	await remove(page, 'Google Gemini', true);
	await expect(row.getByText('No key', { exact: true }).first()).toBeVisible();
	await expect(row.getByRole('button', { name: 'Remove', exact: true })).toHaveCount(0);
	await expect(row.getByRole('textbox', { name: 'Google Gemini Paste the key' })).toHaveValue('');
});
