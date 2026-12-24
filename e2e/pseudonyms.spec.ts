// Pseudonyms (#214): off until asked for in a project's dictionary, a replacement suggested and
// saved on a row, and a document's pseudonymised copy checked, one name left as written (kept
// when the copy is shown again), and exported, the export refused once the dictionary changed. What is replaced, and where, is Rust's, tested in `crates/core` and
// `crates/dictionary`; the mock follows it, simplified.

import { expect, test, type Page } from '@playwright/test';
import { openView } from './helpers.js';

async function dictionary(page: Page): Promise<void> {
	await page
		.getByRole('main')
		.getByRole('navigation', { name: 'Collections' })
		.getByRole('button', { name: 'Dictionary' })
		.click();
	// WebKit may take a while to draw a screen while other workers start.
	await expect(page.getByRole('main').getByRole('textbox', { name: 'Find a name' })).toBeVisible({
		timeout: 15_000
	});
}

test('the dictionary shows no pseudonyms until asked, then a replacement is suggested and saved', async ({
	page
}) => {
	await openView(page, 'project');
	await dictionary(page);
	const main = page.getByRole('main');
	const toggle = main.getByRole('button', { name: 'Pseudonyms' });
	await expect(toggle).toHaveAttribute('aria-pressed', 'false');
	await expect(main.getByRole('columnheader', { name: 'Replace with' })).toHaveCount(0);
	const notice = main.getByRole('note').filter({ hasText: 'not anonymous' });
	await expect(notice).toHaveCount(0);

	await toggle.click();
	await expect(toggle).toHaveAttribute('aria-pressed', 'true');
	await expect(notice).toContainText('A pseudonymised copy is not anonymous');
	await expect(main.getByRole('columnheader', { name: 'Replace with' })).toBeVisible();

	await main.getByRole('button', { name: 'Details of Moussa Traoré' }).click();
	const details = main.locator('tr.details');
	await details.getByRole('button', { name: 'Suggest' }).click();
	const field = details.getByRole('textbox', { name: 'Replacement' });
	await expect(field).toHaveValue('Person 1');
	await details.getByRole('button', { name: 'Save', exact: true }).click();
	const row = main.getByRole('row').filter({ hasText: 'Moussa Traoré' }).first();
	await expect(row).toContainText('Person 1');
	await expect(main.getByRole('button', { name: 'Save the replacement table…' })).toBeVisible();

	// A replacement that is one of the names it replaces hides nothing: refused.
	await field.fill('moussa traore');
	await details.getByRole('button', { name: 'Save', exact: true }).click();
	await expect(main.getByRole('alert')).toContainText(
		'A replacement must differ from the names it replaces.'
	);

	// Hidden again, nothing lost.
	await toggle.click();
	await expect(main.getByRole('columnheader', { name: 'Replace with' })).toHaveCount(0);
	await toggle.click();
	await expect(row).toContainText('Person 1');
});

test('a document of a project with no replacement shows no copy', async ({ page }) => {
	await openView(page, 'document');
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'Results' })).toBeVisible();
	await expect(main.getByRole('heading', { name: 'Pseudonymised copy' })).toHaveCount(0);
});

test('a document’s pseudonymised copy is checked, one name left as written, and exported', async ({
	page
}) => {
	await openView(page, 'document&pseudonyms');
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'Pseudonymised copy' })).toBeVisible();
	await expect(
		main.getByRole('note').filter({ hasText: 'It does not find a name written another way' })
	).toBeVisible();
	await main.getByRole('button', { name: 'Show the pseudonymised copy' }).click();

	const copy = main.locator('.copy');
	await expect(copy).toContainText('Town 1, 12 May 1957');
	await expect(copy).toContainText('Person 1 came to see me');
	await expect(copy).not.toContainText('Moussa Traoré');
	// A name no entry gave a replacement stays, as the notice says.
	await expect(copy).toContainText('Imam Diallo');
	await expect(main.getByRole('heading', { name: 'What was replaced' })).toBeVisible();

	await main
		.getByRole('button', { name: 'Person 1, replacing “Traore Moussa”: leave it as written' })
		.click();
	const left = main.getByRole('button', {
		name: '“Traore Moussa”, left as written: replace it with Person 1'
	});
	await expect(left).toHaveAttribute('aria-pressed', 'true');
	await expect(copy).toContainText('Traore Moussa, as the register spells him');
	await expect(main.getByText('1 left as written')).toBeVisible();

	await main.getByRole('button', { name: 'Export the pseudonymised copy…' }).click();
	await expect(page.getByText('Pseudonymised copy saved.')).toBeVisible();
	const asked = await page.evaluate(
		() =>
			(window as unknown as { __kalamuPseudonyms?: { copy?: Record<string, unknown> } })
				.__kalamuPseudonyms?.copy
	);
	expect(asked?.path).toMatch(/\(pseudonymised\)\.txt$/);
	expect(asked?.sha256).toBe('letter');
	expect(asked?.madeWith).toEqual(expect.any(String));
});

test('a surname still in the copy is listed and underlined, then replaced too', async ({
	page
}) => {
	await openView(page, 'document&pseudonyms');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Show the pseudonymised copy' }).click();
	const copy = main.locator('.copy');
	await expect(copy).toContainText('settled in Town 1. Traoré left that night.');
	await expect(copy.locator('mark')).toHaveText(['Traoré']);
	const list = main.getByRole('list', { name: 'Parts of a replaced name still in the copy' });
	await expect(list).toContainText('Traoré');
	await expect(list).toContainText('part of “Moussa Traoré”');

	await list.getByRole('button', { name: 'Replace with Person 1: “Traoré”' }).click();
	await expect(copy).toContainText('settled in Town 1. Person 1 left that night.');
	await expect(copy.locator('mark')).toHaveCount(0);
	await expect(list).toHaveCount(0);
	// The button pressed is gone: the focus is on what was replaced, not lost.
	await expect(main.getByRole('heading', { name: 'What was replaced' })).toBeFocused();
	// Like any name replaced, it can be left as written where it is someone else's.
	await expect(
		main.getByRole('button', { name: 'Person 1, replacing “Traoré”: leave it as written' })
	).toBeVisible();
});

test('the copy’s analysis says the name it goes out under', async ({ page }) => {
	await openView(page, 'document&pseudonyms');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Show the pseudonymised copy' }).click();
	await main.getByRole('button', { name: 'Analyse this pseudonymised copy…' }).click();
	const dialog = page.getByRole('dialog', { name: 'Analyse this pseudonymised copy' });
	await expect(dialog).toContainText('under the name “Letter from Town 1-pseudonymised.txt”');
});

test('a name left as written is kept, and the export is refused once the dictionary changed', async ({
	page
}) => {
	await openView(page, 'document&pseudonyms');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Show the pseudonymised copy' }).click();
	const copy = main.locator('.copy');
	await main
		.getByRole('button', { name: 'Person 1, replacing “Traore Moussa”: leave it as written' })
		.click();
	await expect(main.getByText('1 left as written')).toBeVisible();

	// Hidden and shown again, as reopening the document does: the choice is still there.
	await main.getByRole('button', { name: 'Hide the copy' }).click();
	await main.getByRole('button', { name: 'Show the pseudonymised copy' }).click();
	await expect(copy).toContainText('Traore Moussa, as the register spells him');
	await expect(main.getByText('1 left as written')).toBeVisible();

	// The dictionary changes after the copy was shown (another window, the dictionary's page).
	await page.evaluate(() =>
		(
			window as unknown as {
				__TAURI_INTERNALS__: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
			}
		).__TAURI_INTERNALS__.invoke('dictionary_set_replacement', {
			project: 'any',
			namespace: 'places',
			item: { kind: 'form', form: 'Bamako' },
			replacement: 'City A'
		})
	);
	await expect(copy).toContainText('Town 1, 12 May 1957');
	await main.getByRole('button', { name: 'Export the pseudonymised copy…' }).click();
	await expect(main.getByRole('alert')).toContainText(
		'The dictionary changed since this copy was shown'
	);
	// Nothing written; the copy shown again is the one the file would hold.
	const written = () =>
		page.evaluate(
			() =>
				(window as unknown as { __kalamuPseudonyms?: { copy?: unknown } }).__kalamuPseudonyms?.copy
		);
	expect(await written()).toBeUndefined();
	await expect(copy).toContainText('City A, 12 May 1957');

	await main.getByRole('button', { name: 'Export the pseudonymised copy…' }).click();
	await expect(page.getByText('Pseudonymised copy saved.')).toBeVisible();
	expect(await written()).toBeDefined();
});

test.describe('in French', () => {
	test.use({ locale: 'fr-FR' });

	test('the dictionary’s control and the copy are named in French', async ({ page }) => {
		await openView(page, 'document&pseudonyms');
		const main = page.getByRole('main');
		await expect(main.getByRole('heading', { name: 'Copie pseudonymisée' })).toBeVisible();
		await expect(main.getByRole('note').filter({ hasText: 'n’est pas anonyme' })).toBeVisible();
		await expect(
			main.getByRole('button', { name: 'Afficher la copie pseudonymisée' })
		).toBeVisible();
	});
});
