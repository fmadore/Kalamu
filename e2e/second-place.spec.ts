// A second place for the safety copies (issue #304): off until asked for in Settings › General ›
// Safety copies; a folder chosen, asked about in plain words, then shown with its copy and a way
// back; refused while a project is kept on this computer; and a copy opened from another
// folder, checked, then listed. What is sent and checked is Rust's, tested in `crates/store` and
// `crates/storage`.

import { expect, test, type Dialog, type Page } from '@playwright/test';

async function open(page: Page, extra = ''): Promise<ReturnType<Page['getByRole']>> {
	await page.goto(`/?mock&view=settings-general${extra}`);
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await expect(main.getByRole('heading', { name: 'A copy in a second place' })).toBeVisible();
	return main;
}

test('off until asked for, then a folder kept with its copy, and the way back', async ({
	page
}) => {
	const main = await open(page);
	await expect(main).toContainText('takes them with it');
	await expect(main.getByRole('button', { name: 'Stop keeping a copy there' })).toHaveCount(0);

	const asked: string[] = [];
	const answer = async (dialog: Dialog) => {
		asked.push(dialog.message());
		await dialog.accept();
	};
	page.on('dialog', answer);
	await main.getByRole('button', { name: 'Also keep a copy in another folder…' }).click();
	await expect(page.getByText('A copy is now kept there too.')).toBeVisible();
	expect(asked[0]).toContain('Kalamu safety copies');
	expect(asked[0]).toContain('Kalamu cannot tell whether a service syncs this folder');
	expect(asked[0]).toContain('your projects and your dictionary');
	await expect(main).toContainText('The newest copy is also kept in this folder:');
	await expect(main).toContainText('Copy there:');

	await main.getByRole('button', { name: 'Stop keeping a copy there' }).click();
	await expect(
		main.getByRole('button', { name: 'Also keep a copy in another folder…' })
	).toBeVisible();
	expect(asked[1]).toContain('The copy already there stays');
	page.off('dialog', answer);
});

test('a disk too small: the toast and the panel both say no copy went there (#381)', async ({
	page
}) => {
	const main = await open(page, '&small');
	page.on('dialog', (dialog) => void dialog.accept());
	await main.getByRole('button', { name: 'Also keep a copy in another folder…' }).click();
	const refusal = 'its disk must keep 1 GB free beyond the copy';
	await expect(page.getByRole('alert').filter({ hasText: refusal })).toContainText(
		'Kalamu will put its copies in this folder from now on.'
	);
	await expect(page.getByText('A copy is now kept there too.')).toHaveCount(0);
	await expect(main.getByRole('status').filter({ hasText: refusal })).toBeVisible();
	await expect(main).toContainText('No copy there yet');
	await expect(main).not.toContainText('Copy there:');
});

test('a folder out of reach, or a project kept here, is said', async ({ page }) => {
	let main = await open(page, '&second=unreachable');
	await expect(main).toContainText('cannot be reached just now');
	main = await open(page, '&second=kept');
	await expect(main).toContainText('No copy is put there while the project “Entretiens”');

	// While a project is kept on this computer, a folder is refused before anything is asked.
	main = await open(page, '&kept');
	let asked = false;
	page.once('dialog', async (dialog) => {
		asked = true;
		await dialog.dismiss();
	});
	await main.getByRole('button', { name: 'Also keep a copy in another folder…' }).click();
	await expect(page.getByText('The project “Entretiens” is kept on this computer')).toBeVisible();
	expect(asked).toBe(false);
});

test('a copy from another folder is checked, listed, and offered', async ({ page }) => {
	const main = await open(page);
	let question = '';
	page.once('dialog', async (dialog) => {
		question = dialog.message();
		// Not now: opening it would restart Kalamu.
		await dialog.dismiss();
	});
	await main.getByRole('button', { name: 'Open a copy from another folder…' }).click();
	await expect(main.getByRole('list', { name: 'Copies kept' })).toContainText(
		'From another folder'
	);
	await expect.poll(() => question).toContain('in place of your job database');
});
