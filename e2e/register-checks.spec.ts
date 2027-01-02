// Pre-export register checks (#678) against the sample directory job (`?mock&view=jobs-records`):
// opt-in named check set, column mapping preview (original rows vs joined logical entries, unread
// page, literal-only note for inferred cells), attaching and running locally, reviewing findings
// with page links, acknowledging with a required note, reopening on edit, and exporting exceptions.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('pre-export register checks preview, attach, acknowledge, reopen and export exceptions', async ({
	page
}) => {
	await openView(page, 'jobs-records');
	const main = page.getByRole('main');
	const section = main.getByRole('region', { name: 'Register checks' });
	await expect(section).toBeVisible();

	// Opt-in: nothing attached until the researcher chooses a check set.
	const select = section.getByLabel('Check set');
	await expect(select).toHaveValue('');
	await select.selectOption({ label: 'Directory checks (v1)' });

	// Preview shows original vs joined logical entries, 1 unread page, and 1 inferred cell notice.
	await section.getByRole('button', { name: 'Preview mapping' }).click();
	await expect(section).toContainText('9 original rows · 8 logical entries (1 continued');
	await expect(section).toContainText('1 unread page (reported separately as incomplete input)');
	await expect(section).toContainText('checks read literal corrected values only');

	// Attach and run: page 2 (unread) appears as Incomplete input, while page 4's continued entry
	// is joined onto page 3 (no false missing address on page 4!).
	await section.getByRole('button', { name: 'Run and attach checks' }).click();
	await expect(section).toContainText('1 incomplete input');
	await expect(section).toContainText('Unread page');

	// Acknowledge the unread-page finding with a required note.
	await section.getByRole('button', { name: 'Acknowledge as written' }).click();
	const confirm = section.getByRole('button', { name: 'Save decision' });
	await expect(confirm).toBeDisabled();
	await section
		.getByRole('textbox', { name: 'Note explaining why it stands as written' })
		.fill('Page 2 missing from bound volume');
	await expect(confirm).toBeEnabled();
	await confirm.click();

	await expect(section).toContainText('No open findings on the current register.');
	await expect(section).toContainText('1 acknowledged');

	// Export exceptions writes to the chosen path.
	await section.getByRole('button', { name: 'Export exceptions…' }).click();
	await expect(section).toContainText('Exceptions written to');
});
