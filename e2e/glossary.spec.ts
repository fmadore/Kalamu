// A translation's glossary (#167): written in New job, counted as Rust reads it, and filled from
// the translations given to a project's dictionary entries. Which terms a page is sent is the
// engine's, tested in `crates/engine`; what a dictionary's glossary holds, in
// `crates/dictionary`.

import { expect, test } from '@playwright/test';
import { openView } from './helpers.js';

test('a glossary is offered for a translation only, and its terms are counted', async ({
	page
}) => {
	const main = await openView(page, 'new');
	await main.getByRole('button', { name: /^Translate a text/ }).click();
	const box = main.getByRole('textbox', { name: 'Glossary' });
	await box.fill('medersa | médersa = madrasa\nno translation here\nzakat = zakāt');
	await expect(main.getByText('2 terms.')).toBeVisible();
	await box.fill('medersa = madrasa');
	await expect(main.getByText('1 term.')).toBeVisible();
	// No project: nothing to take translations from.
	await expect(main.getByRole('button', { name: /^Add this project’s translations/ })).toHaveCount(
		0
	);

	await main.getByRole('button', { name: /^Extract text/ }).click();
	await expect(box).toHaveCount(0);
});

test('a glossary typed before the task has finished loading is kept', async ({ page }) => {
	const main = await openView(page, 'new');
	const choose = main.getByRole('button', { name: /^Translate a text/ });
	// Typed the moment the box is drawn, while the task's prompts and models are still awaited.
	await choose.evaluate((button: HTMLElement) => {
		const typed = new Promise<void>((resolve) => {
			new MutationObserver((_, observer) => {
				const box = document.querySelector<HTMLTextAreaElement>(
					'textarea[aria-labelledby="glossary-title"]'
				);
				if (!box) return;
				observer.disconnect();
				box.value = 'zakat = zakāt';
				box.dispatchEvent(new Event('input', { bubbles: true }));
				resolve();
			}).observe(document.body, { childList: true, subtree: true });
		});
		button.click();
		return typed;
	});
	await expect(main.getByText('1 term.')).toBeVisible();
	await expect(main.getByRole('textbox', { name: 'Glossary' })).toHaveValue('zakat = zakāt');
});

test('a dictionary entry is given a translation, shown in its details and taken away', async ({
	page
}) => {
	const main = await openView(page, 'project');
	await main
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	await expect(main.getByRole('textbox', { name: 'Find a name' })).toBeVisible({
		timeout: 15_000
	});
	await main.getByRole('button', { name: 'Details of Moussa Traoré' }).click();
	const details = main.locator('tr.details');
	const field = details.getByRole('textbox', { name: 'Translation' });
	await expect(field).toBeDisabled();
	await details.getByRole('combobox', { name: 'Language' }).selectOption('en');
	await field.fill('Musa Traore');
	await details.getByRole('button', { name: 'Save the translation' }).click();
	const remove = details.getByRole('button', { name: 'Remove the translation into English' });
	await expect(details.getByText('Musa Traore')).toBeVisible();
	await remove.click();
	await expect(remove).toHaveCount(0);
	await expect(field).toHaveValue('');
});

test('a translation started from a project takes its dictionary’s translations', async ({
	page
}) => {
	const main = await openView(page, 'project');
	const collections = main.getByRole('navigation', { name: 'Collections' });
	await collections.getByRole('button', { name: 'Dictionary' }).click();
	await main.getByRole('button', { name: 'Details of Moussa Traoré' }).click();
	const details = main.locator('tr.details');
	await details.getByRole('combobox', { name: 'Language' }).selectOption('en');
	await details.getByRole('textbox', { name: 'Translation' }).fill('Musa Traore');
	await details.getByRole('button', { name: 'Save the translation' }).click();
	await expect(details.getByText('Musa Traore')).toBeVisible();

	await collections.getByRole('button', { name: /^All documents/ }).click();
	await main.getByRole('checkbox', { name: 'Select Bulletin, May 1957' }).check();
	await main.getByRole('button', { name: 'New job with these' }).click();
	await main.getByRole('button', { name: /^Translate a text/ }).click();
	const box = main.getByRole('textbox', { name: 'Glossary' });
	await box.fill('zakat = zakāt');
	const add = main.getByRole('button', { name: 'Add this project’s translations into English' });
	// Offered once the language is chosen.
	await expect(add).toHaveCount(0);
	await main.getByRole('searchbox', { name: 'Type to find a language' }).fill('English');
	await main.getByRole('searchbox', { name: 'Type to find a language' }).press('Enter');
	await add.click();
	await expect(box).toHaveValue('zakat = zakāt\nMoussa Traoré = Musa Traore');
	await expect(main.getByText('2 terms.')).toBeVisible();
});
