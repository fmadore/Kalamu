// Texts written in a word processor (#590), against the sample data's `?texts`
// (src/lib/dev/mockTexts.ts): an interview saved by LibreOffice with pictures and comments, and field
// notes saved by Word that hold words alone. Kalamu reads the words, and says calmly what it does
// not read: nothing is wrong with the file.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('LibreOffice, RTF, EPUB and HTML files are added like Word files, and unread items are counted', async ({
	page
}) => {
	await openView(page, 'new', '&texts');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: /^Translate a text/ }).click();
	await expect(
		main.getByText('TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF').first()
	).toBeVisible();
	await main.getByRole('button', { name: 'Add files' }).click();

	const row = (name: string) => main.locator('li[data-source]').filter({ hasText: name });
	await expect(row('entretien-kankan.odt')).toContainText('2 pictures and 3 comments not read');
	await expect(row('entretien-kankan.odt')).not.toHaveClass(/warned/);
	await expect(row('notes-terrain.docx')).toBeVisible();
	await expect(row('notes-terrain.docx')).not.toContainText('not read');
	await expect(row('memoire.rtf')).toBeVisible();
	await expect(row('ouvrage.epub')).toContainText('4 pictures not read');
	await expect(row('ouvrage.epub')).not.toHaveClass(/warned/);
	await expect(row('article.html')).toBeVisible();
});
